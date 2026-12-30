'use strict';

function routeGraphic(points) {
    const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
    function draw(tag, attributes) {
        const node = document.createElementNS(svg.namespaceURI, tag);
        for (const [key, value] of Object.entries(attributes)) node.setAttribute(key, value);
        svg.append(node);
    }

    svg.setAttribute('viewBox', '0 0 360 112');
    svg.setAttribute('aria-hidden', 'true');
    draw('path', { class: 'blocks', d: 'M-10 9H360M0 56H360M0 103H370M45 0V112M135 0V112M225 0V112M315 0V112' });
    draw('path', { class: 'river', d: 'M56 -14C92 49 156 28 178 63S250 89 265 133' });
    draw('path', { class: 'roads', d: 'M0 90L90 0M90 112L202 0M230 112L342 0M0 34H360M0 78H360' });
    const coordinates = points.map((level, index) => [24 + 52 * index, 56 + level * 17]);
    const line = coordinates.map(pair => pair.join(',')).join(' ');
    draw('polyline', { class: 'outline', points: line });
    draw('polyline', { class: 'route', points: line });
    for (const [index, [cx, cy]] of coordinates.entries()) {
        const stop = !index || index === coordinates.length - 1;
        draw('circle', { class: stop ? 'terminal' : 'stop', cx, cy, r: stop ? 8 : 5 });
    }
    return svg;
}

function preview(record) {
    const picture = document.createElement('span');
    picture.className = 'picture';
    picture.append(routeGraphic(record.route));
    return picture;
}
