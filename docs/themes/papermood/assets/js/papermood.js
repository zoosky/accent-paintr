// Papermood theme behavior: dark-mode toggle, scroll-to-top, menu scroll
// memory, smooth in-page anchors, and copy buttons on code blocks.
// Interaction model follows hugo-PaperMod.
(function () {
    'use strict';

    var root = document.documentElement;

    // --- theme toggle -----------------------------------------------------
    // The early inline script in base.html.jinja already applied the stored
    // or system preference before first paint; this wires the button.
    var toggle = document.getElementById('theme-toggle');
    if (toggle) {
        toggle.addEventListener('click', function () {
            var next = root.dataset.theme === 'dark' ? 'light' : 'dark';
            root.dataset.theme = next;
            try { localStorage.setItem('pref-theme', next); } catch (e) { /* private mode */ }
        });
    }

    // --- menu scroll position --------------------------------------------
    var menu = document.getElementById('menu');
    if (menu) {
        try {
            var scrollPosition = localStorage.getItem('menu-scroll-position');
            if (scrollPosition) menu.scrollLeft = parseInt(scrollPosition, 10);
        } catch (e) { /* private mode */ }
        var menuScrollTimeout;
        menu.addEventListener('scroll', function () {
            clearTimeout(menuScrollTimeout);
            menuScrollTimeout = setTimeout(function () {
                try { localStorage.setItem('menu-scroll-position', menu.scrollLeft); } catch (e) { /* private mode */ }
            }, 150);
        }, { passive: true });
    }

    // --- footnote back-references -------------------------------------------
    // The renderer links each reference to its definition (sup > a[href="#N"]
    // to div#N) but emits no link back. Give the first reference of each note
    // an id and append a return arrow to the definition. Runs before the
    // anchor wiring below, so the arrows scroll smoothly too.
    var backrefLabel = document.body.dataset.backrefLabel || 'Back to reference';
    document.querySelectorAll('.footnote-reference a[href^="#"]').forEach(function (ref) {
        var noteId = decodeURIComponent(ref.getAttribute('href')).slice(1);
        var note = document.getElementById(noteId);
        if (!note || !note.classList.contains('footnote-definition')) return;
        if (note.querySelector('.footnote-backref')) return; // keep the first reference
        ref.id = 'fnref-' + noteId;
        var back = document.createElement('a');
        back.className = 'footnote-backref';
        back.href = '#fnref-' + noteId;
        back.textContent = '↩';
        back.setAttribute('aria-label', backrefLabel);
        (note.querySelector('p:last-of-type') || note).appendChild(back);
    });

    // --- smooth in-page anchors -------------------------------------------
    document.querySelectorAll('a[href^="#"]').forEach(function (anchor) {
        anchor.addEventListener('click', function (e) {
            var id = this.getAttribute('href').slice(1);
            if (!id) return;
            var target = document.querySelector("[id='" + decodeURIComponent(id) + "']");
            if (!target) return;
            e.preventDefault();
            if (window.matchMedia('(prefers-reduced-motion: reduce)').matches) {
                target.scrollIntoView();
            } else {
                target.scrollIntoView({ behavior: 'smooth' });
            }
            // Move keyboard focus to the target like native anchor
            // navigation, so the next Tab continues from there.
            if (target.tabIndex < 0 && !target.hasAttribute('tabindex')) {
                target.setAttribute('tabindex', '-1');
            }
            target.focus({ preventScroll: true });
            if (id === 'top') {
                history.replaceState(null, '', ' ');
            } else {
                history.pushState(null, '', '#' + id);
            }
        });
    });

    // --- table of contents --------------------------------------------------
    // Beside the text on wide screens it is open, above the text it is closed.
    // The width matches $breakpoint-wide.
    var toc = document.querySelector('details.toc');
    if (toc) {
        var wide = window.matchMedia('(min-width: 1080px)');
        var closedByDefault = !toc.open;
        var placeToc = function () { if (closedByDefault) toc.open = wide.matches; };
        placeToc();
        wide.addEventListener('change', placeToc);

        // Mark the section that is being read.
        var tocLinks = Array.prototype.slice.call(toc.querySelectorAll('a[href^="#"]'));
        var tocTargets = tocLinks.map(function (link) {
            return document.getElementById(decodeURIComponent(link.getAttribute('href').slice(1)));
        });
        var tocTicking = false;
        var markCurrent = function () {
            var current = -1;
            tocTargets.forEach(function (target, i) {
                if (target && target.getBoundingClientRect().top < window.innerHeight * 0.3) current = i;
            });
            tocLinks.forEach(function (link, i) {
                link.classList.toggle('current', i === current);
                if (i === current) link.setAttribute('aria-current', 'true');
                else link.removeAttribute('aria-current');
            });
            tocTicking = false;
        };
        markCurrent();
        window.addEventListener('scroll', function () {
            if (tocTicking) return;
            tocTicking = true;
            requestAnimationFrame(markCurrent);
        }, { passive: true });
    }

    // --- scroll to top ------------------------------------------------------
    var toplink = document.getElementById('top-link');
    if (toplink) {
        var scrollTicking = false;
        window.addEventListener('scroll', function () {
            if (scrollTicking) return;
            scrollTicking = true;
            requestAnimationFrame(function () {
                var threshold = window.innerHeight;
                var shown = document.body.scrollTop > threshold || document.documentElement.scrollTop > threshold;
                toplink.classList.toggle('hidden', !shown);
                scrollTicking = false;
            });
        }, { passive: true });
    }

    // --- seeds of the opening painting --------------------------------------
    // A seed wipes its painting over the last one and changes the command.
    var seeds = document.querySelector('.seeds');
    var seedPicture = document.getElementById('seed-picture');
    if (seeds && seedPicture) {
        var seedLinks = seeds.querySelectorAll('a[data-seed]');
        var seedValue = seeds.querySelector('.seeds-value');
        var wanted = null;
        var showSeed = function (link) {
            wanted = link;
            seedLinks.forEach(function (other) {
                if (other === link) other.setAttribute('aria-current', 'true');
                else other.removeAttribute('aria-current');
            });
            seedValue.textContent = link.dataset.seed;
            var next = new Image();
            next.alt = '';
            next.src = link.href;
            next.decode().then(function () {
                if (wanted !== link) return; // another seed was chosen meanwhile
                var settle = function () {
                    if (wanted === link) seedPicture.src = link.href;
                    next.remove();
                };
                if (window.matchMedia('(prefers-reduced-motion: reduce)').matches) {
                    settle();
                    return;
                }
                next.className = 'is-next';
                next.addEventListener('animationend', settle);
                seedPicture.parentNode.appendChild(next);
            }).catch(function () { seedPicture.src = link.href; });
        };
        seedLinks.forEach(function (link) {
            link.setAttribute('role', 'button');
            link.addEventListener('click', function (e) {
                if (e.metaKey || e.ctrlKey || e.shiftKey) return;
                e.preventDefault();
                showSeed(link);
            });
            link.addEventListener('keydown', function (e) {
                if (e.key !== ' ') return;
                e.preventDefault();
                showSeed(link);
            });
        });
    }

    // --- copy buttons on code blocks ---------------------------------------
    if (document.body.dataset.copyCode !== 'off') {
        var copyLabel = document.body.dataset.copyLabel || 'copy';
        var copiedLabel = document.body.dataset.copiedLabel || 'copied!';
        document.querySelectorAll('.md-content pre').forEach(function (codeblock) {
            // The button sits outside the block, so it stays in place when the
            // code scrolls and is not part of the copied text.
            var container = document.createElement('div');
            container.className = 'code-frame';
            codeblock.parentNode.insertBefore(container, codeblock);
            container.appendChild(codeblock);
            var copybutton = document.createElement('button');
            copybutton.classList.add('copy-code');
            copybutton.textContent = copyLabel;

            function copyingDone() {
                copybutton.textContent = copiedLabel;
                setTimeout(function () { copybutton.textContent = copyLabel; }, 2000);
            }

            copybutton.addEventListener('click', function () {
                if ('clipboard' in navigator) {
                    navigator.clipboard.writeText(codeblock.textContent);
                    copyingDone();
                    return;
                }
                var range = document.createRange();
                range.selectNodeContents(codeblock);
                var selection = window.getSelection();
                selection.removeAllRanges();
                selection.addRange(range);
                try {
                    document.execCommand('copy');
                    copyingDone();
                } catch (e) { /* unsupported */ }
                selection.removeRange(range);
            });

            container.appendChild(copybutton);
        });
    }
})();
