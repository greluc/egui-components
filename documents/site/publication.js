fliederInput(document.body);

const appearance = document.querySelector('#mode');
const printButton = document.querySelector('#print');

function updateAppearance() {
    document.documentElement.dataset.mode = appearance.value;
}

appearance.parentElement.hidden = false;
printButton.hidden = false;
appearance.addEventListener('change', updateAppearance);
printButton.addEventListener('click', () => window.print());
updateAppearance();
