const deck = document.querySelector("main");
const slides = Array.from(deck.querySelectorAll("section"));
const mode = document.querySelector("#mode");
const all = document.querySelector("#all");
const previous = document.querySelector("#back");
const next = document.querySelector("#forward");
const statusLine = document.querySelector("#count");
const preview = deck.querySelector("img[data-light]");
const original = preview?.getAttribute("src");
const contrast = matchMedia("(prefers-contrast: more)");
const brightness = matchMedia("(prefers-color-scheme: light)");
const paper = matchMedia("print");

function applyMode() {
    document.documentElement.dataset.mode = mode.value;
    const enhanced = mode.value === "system" ? contrast.matches : mode.value.endsWith("-contrast");
    deck.toggleAttribute("data-enhanced", enhanced);
    const base = brightness.matches && !paper.matches ? "light" : "dark";
    const system = base + (enhanced ? "-contrast" : "");
    const resolved = mode.value === "system" ? system : mode.value;
    if (preview) preview.src = preview.getAttribute("data-" + resolved) || original;
}

function show() {
    const current = Math.max(0, slides.findIndex(slide => "#" + slide.id === location.hash));
    const overview = all.getAttribute("aria-pressed") === "true";
    slides.forEach((slide, index) => {
        slide.hidden = !overview && index !== current;
    });
    previous.setAttribute("aria-disabled", String(overview || current === 0));
    next.setAttribute("aria-disabled", String(overview || current === slides.length - 1));
    statusLine.textContent = overview ? "All slides" : `${current + 1} of ${slides.length}`;
    statusLine.setAttribute("aria-label", overview ? "All slides" :
        `${statusLine.textContent}. ${slides[current].firstElementChild.textContent}`);
}

function step(direction) {
    const target = direction < 0 ? previous : next;
    if (target.getAttribute("aria-disabled") === "true") return;
    const index = slides.findIndex(slide => !slide.hidden);
    history.pushState(null, "", "#" + slides[index + direction].id);
    show();
}

mode.addEventListener("change", applyMode);
contrast.addEventListener("change", applyMode);
brightness.addEventListener("change", applyMode);
paper.addEventListener("change", applyMode);
all.addEventListener("click", () => {
    all.setAttribute("aria-pressed", String(all.getAttribute("aria-pressed") !== "true"));
    show();
});
previous.addEventListener("click", () => step(-1));
next.addEventListener("click", () => step(1));
window.addEventListener("hashchange", show);
window.addEventListener("keydown", event => {
    if (event.altKey || event.ctrlKey || event.metaKey || event.shiftKey ||
        event.target.closest("select, input, textarea, [contenteditable]")) return;
    const rtl = getComputedStyle(deck).direction === "rtl";
    if (event.key === "ArrowRight") step(rtl ? -1 : 1);
    if (event.key === "ArrowLeft") step(rtl ? 1 : -1);
});

applyMode();
show();
const navigation = document.querySelector("nav");
fliederInput(navigation);
navigation.hidden = false;
