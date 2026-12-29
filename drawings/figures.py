"""Training geometry and technical symbols, in drawing millimetres."""

from itertools import product
from textwrap import wrap

from scene import Circle, INK, VIOLET


def arrow(page, x, y, dx, dy):
    for side in (-0.8, 0.8):
        page.line("DIM", x, y, x + dx * 3 - dy * side, y + dy * 3 + dx * side)


def mechanical(page, centre, example, *, short):
    if not example:
        return
    page.description += " Front view of a 100 by 60 mm rectangle with a centred 20 mm diameter circle."
    page.label("NOTES", 28, 45, "Front view", 4, True)
    plate(page, centre, 96 if short else 126)
    x, y = (190, 65) if short else (28, 201)
    page.label("NOTES", x, y, "Geometry", 4, True, VIOLET)
    notes = ("The circle is centred on both axes of the outer rectangle.",
             "No thickness, material or tolerances are specified. Do not manufacture.")
    lines = (line for note in notes for line in wrap(note, width=38)) if short else notes
    for row, text in enumerate(lines, 1):
        page.label("NOTES", x, y + row*8, text)


def plate(page, centre, y):
    x = centre - 50
    top, bottom = y - 30, y + 30
    page.outline("OUTLINE", x, top, 100, 60)
    page.items.append(Circle("OUTLINE", INK, centre, y, 10, 0.5))
    for a, b in [(-14, -4), (-2, 2), (4, 14)]:
        page.line("CENTRE", centre+a, y, centre+b, y)
        page.line("CENTRE", centre, y+a, centre, y+b)
    for end in (x, x+100):
        page.line("DIM", end, top-2, end, top-20)
    page.line("DIM", x, top-17, x+100, top-17)
    arrow(page, x, top-17, 1, 0)
    arrow(page, x+100, top-17, -1, 0)
    page.label("DIM", centre-3.5, top-20, "100", 4)
    for end in (top, bottom):
        page.line("DIM", x-2, end, x-20, end)
    page.line("DIM", x-17, top, x-17, bottom)
    arrow(page, x-17, top, 0, 1)
    arrow(page, x-17, bottom, 0, -1)
    page.label("DIM", x-25, y+1, "60", 4)
    page.line("DIM", centre+6, y-8, centre+18, y-24)
    page.line("DIM", centre+18, y-24, centre+34, y-24)
    arrow(page, centre+6, y-8, 0.6, -0.8)
    page.label("DIM", centre+20, y-26, "Ø 20", 4)


def terminal(page, x, y):
    page.items.append(Circle("SYMBOL", INK, x, y, 1.5, 0.5))


def symbol_key(page, short):
    heading = (194, 62) if short else (28, 205)
    page.label("NOTES", *heading, "Symbol key", 4, True, VIOLET)
    x, y = (205, 79) if short else (30, 218)
    terminal(page, x, y)
    page.label("NOTES", 220 if short else 36, y+1.3, "Terminal")
    x, y = (205, 100) if short else (73, 218)
    contact(page, x, y)
    page.label("NOTES", x+15, y+1.3, "Open contact")
    x, y = (198, 121) if short else (133, 218)
    page.line("PATH", x, y, x+14, y, 0.5)
    page.label("NOTES", 220 if short else 151, y+1.3, "Connection")


def circuit(page, centre, example, *, short):
    if not short or not example:
        symbol_key(page, short)
    if not example:
        return
    page.description += " Contact S1 opens path A. Paths B and C run straight between like-numbered terminals."
    if short:
        page.description += " Paths A, B and C link pins 1, 2 and 3 of J1 to those of J2 respectively."
    page.label("NOTES", 28, 45, "DEMO-E02 identifies the mating faces. No power source is shown.")
    for i, name in enumerate("ABC", 1):
        y = (30 if short else 46) + i * 36
        for direction, connector in [(-1, "J1"), (1, "J2")]:
            x = centre + direction * 56
            terminal(page, x, y)
            page.label("NOTES", x - 4, y - 6, f"{connector}.{i}", 4, True)
        if i == 1:
            contact(page, centre, y)
            page.label("NOTES", centre - 3, y - 13, "S1", 4, True)
            page.line("PATH", centre-54.5, y, centre-11.5, y, 0.5)
            page.line("PATH", centre+11.5, y, centre+54.5, y, 0.5)
        else:
            page.line("PATH", centre-54.5, y, centre+54.5, y, 0.5)
        page.label("NOTES", centre - 54, y + 8, f"Path {name}")
    if short:
        symbol_key(page, short)


def contact(page, x, y):
    terminal(page, x-10, y)
    terminal(page, x+10, y)
    page.line("SYMBOL", x-8.5, y, x+8.5, y-7, 0.5)


def connector(page, x, name):
    page.label("NOTES", x - 5, 66, name, 5, True, VIOLET)
    page.outline("SYMBOL", x-29, 80, 58, 31)
    page.outline("SYMBOL", x-4, 76, 8, 4)
    for number in range(1, 4):
        pin = x + (number-2) * 17
        terminal(page, pin, 93)
        page.label("NOTES", pin-1.3, 104, str(number), 4)


def connectors(page, centre, example, *, short):
    page.label("FIELDS", 28, 45, "Mating faces viewed from the front with the key at the top."
               if example else "[Viewing direction and key position]", key="Direction")
    if example:
        page.description += " J1 and J2 seen from the mating side with the key up. Pins 1 to 3 run left to right."
        if short:
            page.description += " J1.1 to J2.1 passes through open S1. Pins 2 and 3 connect directly to their counterparts."
        connector(page, centre-42, "J1")
        connector(page, centre+42, "J2")
    schedule(page, centre, example, short)
    page.label("FIELDS", 28, 142 if short else 217,
               "See DEMO-E01 for contact S1. No electrical ratings are defined."
               if example else "[Related drawing and restrictions]", key="Related")


def schedule(page, centre, example, short):
    x, y, width, column = (190, 60, 89, 20) if short else (centre-80, 138, 160, 32)
    page.outline("SCHEDULE", x, y, width, 60)
    for col in (1, 2, 3):
        page.line("SCHEDULE", x+col*column, y, x+col*column, y+60)
    for row in (1, 2, 3):
        page.line("SCHEDULE", x, y+15*row, x+width, y+15*row)
    headers = ("Path", "From", "To", "Via")
    for first, second in product(range(4), repeat=2):
        pin, col = (first, second) if short else (second, first)
        heading = headers[col]
        left, baseline = x+4+col*column, y+9+pin*15
        if pin == 0:
            page.label("SCHEDULE", left, baseline, heading, 4, True, VIOLET)
        else:
            path = "ABC"[pin-1]
            values = [path, f"J1.{pin}", f"J2.{pin}", "S1, open" if pin == 1 else "Direct"]
            page.label("FIELDS", left, baseline, values[col] if example else "[Value]",
                       key=f"{heading}{pin}")
