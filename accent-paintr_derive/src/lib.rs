#![recursion_limit = "128"]
extern crate proc_macro;

use proc_macro2::TokenStream;
use quote::quote;
use syn::{spanned::Spanned, *};

#[proc_macro_derive(UniformSet)]
pub fn validate_fidl_table(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input: DeriveInput = syn::parse(input).unwrap();
    let fields = if let Data::Struct(DataStruct {
        fields: syn::Fields::Named(fields),
        ..
    }) = input.data
    {
        fields
    } else {
        return Error::new(
            input.span(),
            "A uniform set may only be derived from a struct with named fields.",
        )
        .to_compile_error()
        .into();
    };

    impl_uniform_set(input.ident, fields)
}

fn impl_uniform_set(ident: Ident, fields: syn::FieldsNamed) -> proc_macro::TokenStream {
    let mut field_visits = TokenStream::new();

    field_visits.extend(fields.named.into_iter().map(|field| {
        let ident = field.ident.expect("Unwrapping name of named struct field");
        quote!(f(stringify!(#ident), &self.#ident);)
    }));

    quote!(
        impl OwnedUniforms for #ident {
            fn visit_owned_values(&self, mut f: &mut dyn FnMut(&str, &dyn IntoUniformValue)) {
                #field_visits
            }
        }
    )
    .into()
}

/// Makes sliders and options for the command line from the fields of a struct.
///
/// Each field needs `#[parameter(default = ...)]`, and numbers also need `min` and `max`. The first
/// part of the documentation of a field is shown with its option.
#[proc_macro_derive(Parameters, attributes(parameter))]
pub fn derive_parameters(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    impl_parameters(input)
        .unwrap_or_else(Error::into_compile_error)
        .into()
}

fn impl_parameters(input: DeriveInput) -> Result<TokenStream> {
    let Data::Struct(DataStruct {
        fields: Fields::Named(fields),
        ..
    }) = input.data
    else {
        return Err(Error::new(
            input.ident.span(),
            "Parameters needs a struct with named fields",
        ));
    };
    let ident = input.ident;
    let (mut parameters, mut values, mut names) = (vec![], vec![], vec![]);
    let (mut checks, mut photos) = (vec![], vec![]);
    for (i, field) in fields.named.iter().enumerate() {
        let name = field.ident.as_ref().expect("the fields have names");
        let kind = &field.ty;
        let (mut default, mut min, mut max) = (None, None, None);
        for attribute in &field.attrs {
            if attribute.path().is_ident("parameter") {
                attribute.parse_nested_meta(|meta| {
                    let place = if meta.path.is_ident("default") {
                        &mut default
                    } else if meta.path.is_ident("min") {
                        &mut min
                    } else if meta.path.is_ident("max") {
                        &mut max
                    } else {
                        return Err(meta.error("there are only default, min and max"));
                    };
                    *place = Some(meta.value()?.parse::<Expr>()?);
                    Ok(())
                })?;
            }
        }
        // A painting works without a photo.
        if default.is_none() && is_one_of(kind, &["Photo"]) {
            default = Some(parse_quote!(::std::default::Default::default()));
        }
        let Some(default) = default else {
            return Err(Error::new(
                name.span(),
                "this parameter needs #[parameter(default = ...)]",
            ));
        };
        let range = match (min, max) {
            (Some(min), Some(max)) => {
                if [&default, &min, &max].into_iter().all(is_constant) {
                    checks.push(check(kind, &default, &min, &max));
                }
                quote!(Some((#min, #max)))
            }
            (None, None) if !is_number(kind) => quote!(None),
            _ => {
                return Err(Error::new(
                    name.span(),
                    "a number needs a range: #[parameter(default = ..., min = ..., max = ...)]",
                ));
            }
        };
        let default = match is_one_of(kind, &["String"]) {
            true => quote!(::std::string::String::from(#default)),
            false => quote!(#default),
        };
        let option = kebab(&name.to_string());
        let help = first_paragraph(&field.attrs);
        parameters.push(quote!(
            ::accent_paintr::parameters::Parameter::new::<#kind>(#option, #help, #range, #default)
        ));
        values.push(quote!(::accent_paintr::parameters::ParameterType::to_value(&self.#name)));
        names.push(quote!(
            #name: ::accent_paintr::parameters::ParameterType::from_value(&values[#i])
        ));
        photos.push(quote!(::accent_paintr::parameters::ParameterType::photo(&mut self.#name)));
    }
    Ok(quote!(
        #(#checks)*

        impl ::accent_paintr::parameters::Parameters for #ident {
            fn parameters() -> ::std::vec::Vec<::accent_paintr::parameters::Parameter> {
                ::std::vec![#(#parameters),*]
            }

            fn values(&self) -> ::std::vec::Vec<::accent_paintr::parameters::Value> {
                ::std::vec![#(#values),*]
            }

            fn from_values(values: &[::accent_paintr::parameters::Value]) -> Self {
                Self { #(#names),* }
            }

            fn photos(&mut self) -> ::std::vec::Vec<&mut ::accent_paintr::parameters::Photo> {
                let photos: ::std::vec::Vec<
                    ::std::option::Option<&mut ::accent_paintr::parameters::Photo>
                > = ::std::vec![#(#photos),*];
                photos.into_iter().flatten().collect()
            }
        }
    ))
}

/// Makes a parameter with a list of choices from an enum. The variants cannot have values.
#[proc_macro_derive(Choice)]
pub fn derive_choice(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    impl_choice(input)
        .unwrap_or_else(Error::into_compile_error)
        .into()
}

fn impl_choice(input: DeriveInput) -> Result<TokenStream> {
    let ident = input.ident;
    let variants: Vec<_> = match input.data {
        Data::Enum(data) => data.variants.into_iter().collect(),
        _ => vec![],
    };
    let has_values = variants.iter().any(|v| !matches!(v.fields, Fields::Unit));
    if variants.is_empty() || has_values {
        return Err(Error::new(
            ident.span(),
            "Choice needs an enum whose variants have no values",
        ));
    }
    let variants: Vec<_> = variants.into_iter().map(|variant| variant.ident).collect();
    let names = variants.iter().map(|variant| kebab(&variant.to_string()));
    let places = 0..variants.len();
    let first = &variants[0];
    let places_back = places.clone();
    Ok(quote!(
        impl ::accent_paintr::parameters::ParameterType for #ident {
            fn kind(_: ::std::option::Option<(f64, f64)>) -> ::accent_paintr::parameters::Kind {
                ::accent_paintr::parameters::Kind::Choice(&[#(#names),*])
            }

            fn to_value(&self) -> ::accent_paintr::parameters::Value {
                ::accent_paintr::parameters::Value::Choice(match self {
                    #(Self::#variants => #places),*
                })
            }

            fn from_value(value: &::accent_paintr::parameters::Value) -> Self {
                match value {
                    #(::accent_paintr::parameters::Value::Choice(#places_back) => Self::#variants,)*
                    _ => Self::#first,
                }
            }
        }
    ))
}

/// Returns code that does not compile if the default is not in the range. Then a preview with `--watch`
/// goes on with the old code.
fn check(kind: &Type, default: &Expr, min: &Expr, max: &Expr) -> TokenStream {
    let is_whole = is_one_of(kind, &WHOLE);
    quote!(
        const _: () = {
            let (default, min, max): (#kind, #kind, #kind) = (#default, #min, #max);
            assert!(
                min <= default && default <= max,
                "the default of a parameter has to be from min to max"
            );
            assert!(
                !#is_whole || (min as f64 >= -9007199254740992. && max as f64 <= 9007199254740992.),
                "a parameter can have whole numbers up to 2^53"
            );
        };
    )
}

/// Whether the compiler can surely calculate the value.
fn is_constant(value: &Expr) -> bool {
    match value {
        Expr::Lit(_) | Expr::Path(_) => true,
        Expr::Unary(value) => is_constant(&value.expr),
        _ => false,
    }
}

const WHOLE: [&str; 10] = [
    "u8", "u16", "u32", "u64", "usize", "i8", "i16", "i32", "i64", "isize",
];

fn is_one_of(kind: &Type, names: &[&str]) -> bool {
    matches!(kind, Type::Path(path) if names.iter().any(|name| path.path.is_ident(name)))
}

fn is_number(kind: &Type) -> bool {
    is_one_of(kind, &WHOLE) || is_one_of(kind, &["f32", "f64"])
}

/// Returns a name as it is written on the command line: `ring_count` and `RingCount` become
/// `ring-count`.
fn kebab(name: &str) -> String {
    let mut text = String::new();
    for letter in name.trim_start_matches("r#").chars() {
        if letter == '_' {
            text.push('-');
            continue;
        }
        if letter.is_uppercase() && !text.is_empty() && !text.ends_with('-') {
            text.push('-');
        }
        text.extend(letter.to_lowercase());
    }
    text.trim_matches('-').to_string()
}

fn first_paragraph(attributes: &[Attribute]) -> String {
    let lines = attributes.iter().filter_map(|attribute| {
        let Meta::NameValue(meta) = &attribute.meta else {
            return None;
        };
        match &meta.value {
            Expr::Lit(ExprLit {
                lit: Lit::Str(text),
                ..
            }) if meta.path.is_ident("doc") => Some(text.value().trim().to_string()),
            _ => None,
        }
    });
    let lines: Vec<_> = lines.take_while(|line| !line.is_empty()).collect();
    lines.join(" ")
}
