---
title: Scripts
---

```paintr
title: The quiet hours before a storm
seed: 42
---
background("#0b1020");
for i in 0..60 {
    let y = 390 + i * 4;
    let wave = [];
    for x in 0..61 {
        wave.push([x * 20, y + noise(x * 0.2, i * 0.3) * 8]);
    }
    line(wave, "#4e8098", 1.2, 0.5);
}
title("#f4efe6");
```

Too many lists:

```paintr
title: A
---
background("#000");
fn fill(depth) {
    let a = [];
    a.pad(9000, [1, 2]);
    let b = a; let c = a; let d = a; let e = a; let f = a; let g = a; let h = a;
    if depth > 0 { fill(depth - 1); }
    a.len() + b.len() + c.len() + d.len() + e.len() + f.len() + g.len() + h.len()
}
fill(28);
```

The next picture still works:

```paintr
title: Afterwards
---
background("#102030");
circle(900, 200, 90, "#f6dfa4");
```

Too much work:

```paintr
title: A
---
background("#000");
loop { }
```

```paintr
title: A
---
let a = [];
for i in 0..9900 { a.push([i, 1]); }
loop { let b = a + []; if b == a { b = 1; } }
```

Mistakes:

```paintr
title: A
---
background("#000");
circle(1, 2, 3, "<b>red</b>");
```

```paintr
title: A
---
background("#000");
let a = true ? 1 : 2;
```
