"""Convierte una imagen a trama de semitonos con HALFTONERS (pestaña IA de Euroecosia).

Uso:
    py -3.11 halftone_infer.py <carpeta-proyecto> <checkpoint.pt> <imagen-entrada> <png-salida>
"""
import importlib.util
import sys
from pathlib import Path

import numpy as np
import torch
from PIL import Image

MAX_SIDE = 1024


def load_training_module(project: Path):
    src = project / "train_halftoners.py"
    spec = importlib.util.spec_from_file_location("halftoners_lib", src)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def main() -> int:
    if len(sys.argv) != 5:
        print(__doc__, file=sys.stderr)
        return 2
    project, checkpoint, source, output = (Path(a) for a in sys.argv[1:5])
    for path in (checkpoint, source):
        if not path.is_file():
            print(f"no existe: {path}", file=sys.stderr)
            return 1
    ht = load_training_module(project)
    device = "cuda" if torch.cuda.is_available() else "cpu"
    model = ht.HALFTONERS().to(device)
    state = torch.load(checkpoint, map_location=device, weights_only=False)
    model.load_state_dict(state["model"])
    model.eval()
    image = Image.open(source).convert("L")
    if max(image.size) > MAX_SIDE:
        scale = MAX_SIDE / max(image.size)
        image = image.resize((max(1, round(image.width * scale)), max(1, round(image.height * scale))), Image.BICUBIC)
    x = torch.from_numpy(np.asarray(image, dtype=np.float32) / 255.0)[None, None].to(device)
    with torch.no_grad():
        halftoned = ht.argmax_actions(model(x, torch.randn_like(x)))
    trama = (halftoned[0, 0].cpu().numpy() * 255).astype(np.uint8)
    Image.fromarray(trama, mode="L").save(output)
    print("ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
