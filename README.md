# Monty the Pet (Rust)

Ultralehký desktopový mazlíček napsaný v Rustu s důrazem na výkon, minimální alokace a nízkou spotřebu paměti.

## Co umí
- Výchozí klidový režim u **pravého dolního okraje** obrazovky.
- **11 animací (74 snímků)** vestavěných přímo do jediné binárky (`include_bytes!`).
- **360° sledování kurzoru** přes 16směrný kruh hlavy (řádky 9 a 10).
- **Dynamické nálady** (`Chill`, `Curious`, `Playful`, `Sleepy`, `Affectionate`) a autonomní chování.
- **Efektivní správa paměti:** jedno dekódování atlasu do `Box<[u32]>`, zero-allocation stavový automat (`Copy` enumy) a adaptivní snímková frekvence (30 FPS pohyb / ~12 FPS spánek).

## Ovládání
- **Levé kliknutí na Montyho:** pohlazení (zamávání nebo radostný poskok).
- **`A`:** automatický režim nálad (výchozí).
- **`F`:** sledování kurzoru hlavou.
- **`C`:** honění kurzoru po spodní liště.
- **`H`:** okamžitý návrat do pravého dolního rohu.
- **`Esc` nebo pravé kliknutí:** ukončení aplikace.

## Lokální sestavení
```bash
cd rust-monty
cargo test
cargo build --release
```

## Kompilace přímo v GitHubu
Stačí nahrát repozitář na GitHub — workflow `.github/workflows/build-rust.yml` automaticky spustí testy a zkompiluje samostatné binárky pro **Windows (.exe)**, **Linux** a **macOS (Apple Silicon)**.
