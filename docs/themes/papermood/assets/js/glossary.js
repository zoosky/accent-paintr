// The filter of the glossary page. It shows the terms that contain the text.
(function () {
    var glossary = document.getElementById('glossary');
    if (!glossary) return;
    var label = glossary.querySelector('.glossary-filter');
    var input = label.querySelector('input');
    var empty = glossary.querySelector('.glossary-empty');
    var groups = Array.from(glossary.querySelectorAll('.glossary-group'));

    function apply() {
        var text = input.value.trim().toLowerCase();
        var count = 0;
        groups.forEach(function (group) {
            var shown = 0;
            group.querySelectorAll('.glossary-term').forEach(function (term) {
                var links = Array.from(term.querySelectorAll('dt')).find(function (name) {
                    return name.textContent === 'Other names';
                });
                // Not the related terms, or else a search for one finds all others.
                var content = term.querySelector('h3').textContent + ' ' +
                    term.querySelector('p').textContent + ' ' +
                    (links ? links.nextElementSibling.textContent : '');
                term.hidden = content.toLowerCase().indexOf(text) < 0;
                if (!term.hidden) shown += 1;
            });
            group.hidden = shown === 0;
            count += shown;
            var letter = glossary.querySelector('.glossary-letters a[href="#' + group.querySelector('h2').id + '"]');
            letter.hidden = shown === 0;
        });
        empty.textContent = count === 0 ? 'No term contains this text.' : '';
    }

    label.hidden = false;
    input.addEventListener('input', apply);
    // The browser can keep the text when a reader comes back to the page.
    apply();
    // A link to a term or a letter needs a list without a filter.
    window.addEventListener('hashchange', function () {
        var target = document.getElementById(location.hash.slice(1));
        if (target && target.closest('[hidden]')) {
            input.value = '';
            apply();
            target.scrollIntoView();
        }
    });
})();
