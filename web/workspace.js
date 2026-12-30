'use strict';

function fliederCommands(bar, trigger, navigation) {
    const menu = document.getElementById(trigger.getAttribute('aria-controls'));
    const commands = Array.from(bar.querySelectorAll('[data-priority]'))
        .sort((a, b) => Number(a.dataset.priority) - Number(b.dataset.priority));
    const places = commands.map(command => {
        const place = document.createComment('');
        command.before(place);
        return place;
    });
    const restore = index => {
        const command = commands[index];
        command.removeAttribute('role');
        command.removeAttribute('tabindex');
        places[index].after(command);
    };

    function arrange() {
        if (!bar.clientWidth || menu.matches(':popover-open')) return;
        const active = document.activeElement;
        for (const [index, command] of commands.entries()) {
            if (bar.contains(command)) continue;
            restore(index);
        }
        for (const command of commands) {
            if (bar.firstElementChild.offsetTop + bar.firstElementChild.offsetHeight > trigger.offsetTop) break;
            command.setAttribute('role', 'menuitem');
            command.tabIndex = -1;
            menu.prepend(command);
            if (active === command) trigger.focus();
        }
    }

    const observer = new ResizeObserver(() => requestAnimationFrame(arrange));
    observer.observe(bar);
    observer.observe(trigger);
    menu.addEventListener('toggle', arrange);
    bar.addEventListener('focusin', () => {
        if (menu.matches(':popover-open')) navigation.close();
    });
    return arrange;
}

function fliederInspector(split, details, back) {
    const inspector = document.getElementById(details.getAttribute('aria-controls'));
    const list = split.firstElementChild;
    const narrow = matchMedia('(width < 52.5rem)');

    function update(open) {
        const focused = document.activeElement;
        const inside = inspector.contains(focused);
        list.hidden = narrow.matches && open;
        inspector.hidden = narrow.matches && !open;
        details.hidden = !narrow.matches || open;
        back.hidden = !narrow.matches;
        details.setAttribute('aria-expanded', !inspector.hidden);
        if (narrow.matches && open && !inside) back.focus();
        else if (narrow.matches && inside && !open) details.focus();
        else if (focused === back || focused === details) inspector.querySelector('[tabindex]').focus();
    }
    details.addEventListener('click', () => update(true));
    back.addEventListener('click', () => {
        update(false);
        details.focus();
    });
    narrow.addEventListener('change', () => update(inspector.contains(document.activeElement)));
    update(false);
    return () => update(false);
}

function fliederRange(input, output, unit) {
    const show = () => {
        const formatted = new Intl.NumberFormat(input.lang || document.documentElement.lang).format(input.valueAsNumber);
        const value = formatted + ' ' + unit;
        input.setAttribute('aria-valuetext', value);
        output.value = value;
    };
    input.addEventListener('input', show);
    show();
    return show;
}
