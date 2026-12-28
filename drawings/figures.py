"""Training geometry and technical symbols, in drawing millimetres."""

from scene import Circle, INK, VIOLET


def arrow(page, x, y, dx, dy):
    for side in (-0.8, 0.8):
        page.line("DIM", x, y, x + dx * 3 - dy * side, y + dy * 3 + dx * side)


def mechanical(page, centre, example):
    if not example:
        return
    page.description += " Front view of a 100 by 60 mm rectangle with a centred 20 mm diameter circle."
    x = centre - 50
    page.label("NOTES", 28, 45, "Front view", 4, True)
    page.outline("OUTLINE", x, 96, 100, 60)
    page.items.append(Circle("OUTLINE", INK, centre, 126, 10, 0.5))
    for a, b in [(-14, -4), (-2, 2), (4, 14)]:
        page.line("CENTRE", centre+a, 126, centre+b, 126)
        page.line("CENTRE", centre, 126+a, centre, 126+b)
    for end in (x, x+100):
        page.line("DIM", end, 94, end, 76)
    page.line("DIM", x, 79, x+100, 79)
    arrow(page, x, 79, 1, 0)
    arrow(page, x+100, 79, -1, 0)
    page.label("DIM", centre-3.5, 76, "100", 4)
    for end in (96, 156):
        page.line("DIM", x-2, end, x-20, end)
    page.line("DIM", x-17, 96, x-17, 156)
    arrow(page, x-17, 96, 0, 1)
    arrow(page, x-17, 156, 0, -1)
    page.label("DIM", x-25, 127, "60", 4)
    page.line("DIM", centre+6, 118, centre+18, 102)
    page.line("DIM", centre+18, 102, centre+34, 102)
    arrow(page, centre+6, 118, 0.6, -0.8)
    page.label("DIM", centre+20, 100, "Ø 20", 4)
    page.label("NOTES", 28, 201, "Geometry", 4, True, VIOLET)
    page.label("NOTES", 28, 209, "The circle is centred on both axes of the outer rectangle.")
    page.label("NOTES", 28, 217, "No thickness, material or tolerances are specified. Do not manufacture.")


def terminal(page, x, y):
    page.items.append(Circle("SYMBOL", INK, x, y, 1.5, 0.5))


def circuit(page, centre, example):
    page.label("NOTES", 28, 205, "Symbol key", 4, True, VIOLET)
    terminal(page, 30, 218)
    page.label("NOTES", 36, 219.3, "Terminal")
    contact(page, 73, 218)
    page.label("NOTES", 88, 219.3, "Open contact")
    page.line("PATH", 133, 218, 147, 218, 0.5)
    page.label("NOTES", 151, 219.3, "Connection")
    if not example:
        return
    page.description += " Contact S1 opens path A. Paths B and C run straight between like-numbered terminals."
    page.label("NOTES", 28, 45, "DEMO-E02 identifies the mating faces. No power source is shown.")
    for i, name in enumerate("ABC", 1):
        y = 46 + i * 36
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


def connectors(page, centre, example):
    page.label("FIELDS", 28, 45, "Mating faces viewed from the front with the key at the top."
               if example else "[Viewing direction and key position]", key="Direction")
    if example:
        page.description += " J1 and J2 seen from the mating side with the key up. Pins 1 to 3 run left to right."
        connector(page, centre-42, "J1")
        connector(page, centre+42, "J2")
    x = centre-80
    page.outline("SCHEDULE", x, 138, 160, 60)
    for offset in (32, 64, 96):
        page.line("SCHEDULE", x+offset, 138, x+offset, 198)
    for row in (1, 2, 3):
        page.line("SCHEDULE", x, 138+15*row, x+160, 138+15*row)
    for col, heading in enumerate(("Path", "From", "To", "Via")):
        page.label("SCHEDULE", x+4+col*32, 147, heading, 4, True, VIOLET)
        for pin, path in enumerate("ABC", 1):
            values = [path, f"J1.{pin}", f"J2.{pin}", "S1, open" if pin == 1 else "Direct"]
            page.label("FIELDS", x+4+col*32, 147+pin*15, values[col] if example else "[Value]",
                       key=f"{heading}{pin}")
    page.label("FIELDS", 28, 217, "See DEMO-E01 for contact S1. No electrical ratings are defined."
               if example else "[Related drawing and restrictions]", key="Related")
