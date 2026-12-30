'use strict';

function fliederNavigation(root) {
    const byId = id => root.ownerDocument.getElementById(id);
    const controlled = item => byId(item.getAttribute('aria-controls'));
    const strip = root.querySelector('[role="menubar"]');
    let opener;
    let source;
    let previous;
    let leftAlt = false;

    function items(list) {
        return Array.from(list.querySelectorAll(':scope > button')).filter(item => !item.hidden && !item.disabled);
    }

    function focus(button) {
        for (const item of items(button.parentElement)) item.tabIndex = item === button ? 0 : -1;
        button.focus({ preventScroll: true });
        button.scrollIntoView({ block: 'nearest', inline: 'nearest' });
    }

    function activate(tab) {
        for (const item of items(tab.parentElement)) {
            item.setAttribute('aria-selected', item === tab);
            controlled(item).hidden = item !== tab;
        }
        focus(tab);
    }

    function close(restore = false) {
        if (!opener) return;
        const button = opener;
        opener = null;
        controlled(button).hidePopover();
        button.setAttribute('aria-expanded', 'false');
        if (restore) source.focus();
    }

    function position() {
        if (!opener) return;
        const menu = controlled(opener);
        const box = opener.getBoundingClientRect();
        const left = getComputedStyle(opener).direction === 'rtl' ? box.right - menu.offsetWidth : box.left;
        const top = box.bottom + menu.offsetHeight <= innerHeight ? box.bottom : box.top - menu.offsetHeight;
        menu.style.left = Math.max(0, Math.min(innerWidth - menu.offsetWidth, left)) + 'px';
        menu.style.top = Math.max(0, Math.min(innerHeight - menu.offsetHeight, top)) + 'px';
    }

    function open(button, last = false, invoker = button) {
        close();
        if (button.parentElement === strip) focus(button);
        opener = button;
        source = invoker;
        const menu = controlled(button);
        button.setAttribute('aria-expanded', 'true');
        menu.showPopover();
        position();
        focus(items(menu).at(last ? -1 : 0));
    }

    function toggleMenuBar() {
        if (!strip) return;
        if (opener || strip.contains(document.activeElement)) {
            close(true);
            previous?.focus();
        } else {
            previous = document.activeElement;
            focus(items(strip)[0]);
        }
    }

    function move(event, current, vertical) {
        const list = current.parentElement;
        const forward = vertical ? 'ArrowDown' : 'ArrowRight';
        const back = vertical ? 'ArrowUp' : 'ArrowLeft';
        const buttons = items(list);
        const step = !vertical && getComputedStyle(list).direction === 'rtl' ? -1 : 1;
        const index = buttons.indexOf(current);
        const next = {
            Home: 0, End: -1,
            [forward]: (index + step) % buttons.length,
            [back]: (index - step) % buttons.length
        }[event.key];
        if (typeof next !== 'number') return;
        event.preventDefault();
        const target = buttons.at(next);
        if (current.role === 'tab') activate(target);
        else if (opener && list === strip) open(target);
        else focus(target);
    }

    root.addEventListener('keydown', event => {
        if (event.defaultPrevented || event.isComposing || event.target.closest('dialog')) return;
        leftAlt = event.code === 'AltLeft' && !event.repeat && !event.ctrlKey && !event.shiftKey && !event.metaKey;
        if (event.altKey || event.ctrlKey || event.metaKey || event.shiftKey || event.getModifierState('AltGraph')) return;
        const button = event.target.closest('button');
        if (event.key === 'F10' && strip) {
            event.preventDefault();
            if (!event.repeat) toggleMenuBar();
        } else if (event.key === 'Escape' && (opener || strip?.contains(button))) {
            event.preventDefault();
            if (opener) close(true);
            else previous?.focus();
        } else if (event.key === 'Tab' && opener) {
            close(true);
        } else if (button?.hasAttribute('data-explanation') && event.key === 'F1') {
            event.preventDefault();
            byId(button.dataset.explanation).showModal();
        } else if (button?.getAttribute('aria-haspopup') === 'menu' && ['ArrowDown', 'ArrowUp'].includes(event.key)) {
            event.preventDefault();
            open(button, event.key === 'ArrowUp');
        } else if (button?.parentElement.role === 'menu') {
            if (opener?.parentElement === strip && ['ArrowLeft', 'ArrowRight'].includes(event.key)) {
                move(event, opener, false);
            } else move(event, button, true);
        } else if (button && ['menubar', 'tablist'].includes(button.parentElement.role)) {
            move(event, button, false);
        }
    });
    root.addEventListener('keyup', event => {
        if (event.code === 'AltLeft' && leftAlt && !event.defaultPrevented) toggleMenuBar();
        leftAlt = false;
    });
    root.addEventListener('pointerdown', event => {
        leftAlt = false;
        if (opener && !opener.contains(event.target) && !event.target.closest('[role="menu"], dialog')) close();
    });
    root.addEventListener('click', event => {
        const button = event.target.closest('button');
        if (!button) return;
        if (button.role === 'tab') activate(button);
        if (button.getAttribute('aria-haspopup') === 'menu') {
            if (button === opener) close(true);
            else open(button);
        } else if (button.role === 'menuitem') {
            if (button.getAttribute('aria-disabled') === 'true') {
                event.preventDefault();
                event.stopPropagation();
                if (button.dataset.explanation) byId(button.dataset.explanation).showModal();
            } else close(true);
        }
    }, true);
    strip?.addEventListener('focusin', event => {
        if (event.relatedTarget && !strip.contains(event.relatedTarget) && !event.relatedTarget.closest('[role="menu"]')) {
            previous = event.relatedTarget;
        }
    });
    window.addEventListener('blur', () => { leftAlt = false; });
    window.addEventListener('resize', position);
    root.addEventListener('scroll', position, true);
    return { close, open, activate };
}
