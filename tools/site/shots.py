"""Convertit target/shots/*.png en WebP : 1440 px de large pour un ordinateur, 780 px pour un telephone."""
from pathlib import Path
from PIL import Image

root = Path(__file__).resolve().parents[2]
out = root / "crates/rustui-site/public/shots"
out.mkdir(parents=True, exist_ok=True)
for png in sorted((root / "target/shots").glob("*.png")):
    image = Image.open(png).convert("RGB")
    if "-desktop-" in png.name:
        image = image.resize((1440, 900), Image.LANCZOS)
    image.save(out / f"{png.stem}.webp", quality=84, method=6)
print(sum(f.stat().st_size for f in out.iterdir()) // 1024, "Ko")
