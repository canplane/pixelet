# asset

Every model, texture and skin the client draws with, and what they are made
from. Data, not code — nothing in the repository imports a file from here.

- `content/` is what ships. A catalog names a file by its path under it; the
  client fetches it from the bucket by the SHA-256 of its bytes, which where it
  lies does not change.
- `raw/` is what came in, as it came: what a tool turns into `content/` or into
  code. What can surely be fetched again is not kept: `raw/sky/`, NASA's Moon
  and CDS's stars, and `raw/material/`, ambientCG's materials, fetched by
  `make download-moon`, `make download-star` and `make download-material`.

```
asset/
├── content/
│   ├── character/  the people and the pets a player can be (Kenney)
│   ├── decor/      tree/, car/, skin.png: pixelet's own (script/model.py); boats, trains (Kenney)
│   ├── material/   what varies a cube's color, and its surface (ambientCG, CC0)
│   └── sky/        the Moon's near side (NASA), cloud/: the cumulus and stratus (Quaternius, CC0)
└── raw/
    ├── material/   ambientCG's materials, as fetched
    ├── place/      symbol/: the place icons (Mapbox's Maki, CC0), drawn into code
    └── sky/        moon/, star/: NASA's map and CDS's catalog, as fetched
```

## What to run, and when

Each but the models' is a binary of `pxl-tool` (`rust/tool`), run by make.

### After changing anything under `content/`

```sh
make ingest-asset
```

It writes every file to `./out/asset/<sha256>.<ext>`, measures every model's extent out of its glTF, and writes
the table that names them, `spec/spec/asset/ingest.json5`, and draws
`raw/place/symbol/` into the code that carries the place icons. Then it writes
what the spec generates from the table.

**Commit the table and what it generates with the asset change, and upload
before deploying.** The shipped palette reads that table, and a key it names
that is not in the bucket is a 404 on the live site. The upload is a sync of
`./out/asset` to the bucket's `asset/` prefix, one type at a time so each
carries its content type, with no content encoding and
`public, max-age=31536000, immutable`:

```sh
for t in glb:model/gltf-binary png:image/png webp:image/webp; do
  AWS_REQUEST_CHECKSUM_CALCULATION=when_required aws s3 sync ./out/asset s3://pixelet-bucket/asset \
    --profile r2 --exclude "*" --include "*.${t%%:*}" \
    --content-type ${t#*:} --cache-control "public, max-age=31536000, immutable"
done
```

### After changing a tree or a car

```sh
./script/model.py
```

It makes every model of `content/decor/tree/` and `content/decor/car/` and the
one skin they share, `content/decor/skin.png`, the same each time. Run the ingest afterward.

### After changing what a material is made from

```sh
make download-material
```

It fetches each of the `sources` of `spec/spec/asset/material.json5` from ambientCG into
`raw/material/` and writes the two sheets of `content/material/`, a tile a
material: how its color varies about its mean, and its normal and roughness. Run
the ingest afterward. A cube's color and material are `color.json5`'s, and
changing them needs no sheet.

### After changing the Moon's map

```sh
make download-moon
```

It fetches the CGI Moon Kit's 1K color map into `raw/sky/moon/`, cuts the near
side, takes it to gray reflectance and writes `content/sky/moon.png`, and prints
the face's mean, which pxl-render frame/shader/word.rs `MOON_MAP_MEAN` has to
equal. Run the ingest afterward.

The imagery is not here: it is the imagery layer's, its source in
`infra/imagery/` and both its forms, the tiles and the global image, in the
layer's set, `out/imagery/`.
