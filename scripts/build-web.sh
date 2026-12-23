#!/bin/bash
set -e
echo "Building rc-ambrosia-yew..."

# Build WASM
cargo build --target wasm32-unknown-unknown --release

# Find wasm file  
WASM_FILE=$(find target/wasm32-unknown-unknown/release -maxdepth 1 -name "*.wasm" | head -1)
echo "WASM: $(ls -lh $WASM_FILE)"

# Clean dist
rm -rf dist
mkdir -p dist/images

# Run wasm-bindgen directly to dist/
wasm-bindgen "$WASM_FILE" --target web --out-dir dist --out-name rc-ambrosia-yew

# Copy public assets
cp -r public/* dist/ 2>/dev/null || true
cp -r public/images/* dist/images/ 2>/dev/null || true
rm -f dist/ambrosia-*.jpg dist/images/ATTRIBUTION.md 2>/dev/null || true  # Remove from root if copied
cp -r public/images/ATTRIBUTION.md dist/images/ 2>/dev/null || true

# Copy CSS
for css in tailwind tokens base components chapters; do
    cp src/styles/${css}.css dist/ 2>/dev/null || true
done

# Generate index.html
# File names carry no hash and JS/WASM are cached as immutable, so each build needs new URLs.
BUILD_ID=$(cat dist/*.js dist/*.wasm dist/*.css | sha256sum | cut -c1-12)

cat > dist/index.html << 'HTMLEOF'
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />
    <title>Ambrosia — Food of the Gods</title>
    <meta name="description" content="Discover the Ambrosia apple — a chance seedling from British Columbia, named after the food of the gods in Greek mythology." />
    <meta name="theme-color" content="#FFF8DA" />
    <meta property="og:type" content="article" />
    <meta property="og:title" content="Ambrosia — Food of the Gods" />
    <meta property="og:description" content="A chance seedling from British Columbia, named after the mythical food that granted immortality." />
    <meta property="og:image" content="/og-image.png" />
    <meta name="twitter:card" content="summary_large_image" />
    <meta name="twitter:title" content="Ambrosia — Food of the Gods" />
    <meta name="twitter:description" content="An interactive editorial article about the Ambrosia apple variety." />
    <script type="application/ld+json">
    {"@context":"https://schema.org","@type":"Article","headline":"Ambrosia — Food of the Gods","description":"An interactive editorial about the Ambrosia apple variety.","author":{"@type":"Person","name":"Ricardo Camilo"},"publisher":{"@type":"Person","name":"Ricardo Camilo"},"about":"Ambrosia Apple (Malus domestica)"}
    </script>
    <script src="https://cdn.counter.dev/script.js" data-id="f30df6f3-776d-4154-959d-0210ac8a8325" data-utcoffset="-3"></script>
    <script src="https://www.clarity.ms/tag/vtlmgkvzek" async></script>
    <script async src="https://www.googletagmanager.com/gtag/js?id=G-GZGTXLX0G6"></script>
    <script>
      window.dataLayer = window.dataLayer || [];
      function gtag(){dataLayer.push(arguments);}
      gtag('js', new Date());
      gtag('config', 'G-GZGTXLX0G6');
    </script>
    <link rel="preconnect" href="https://fonts.googleapis.com" />
    <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin />
    <link href="https://fonts.googleapis.com/css2?family=Anek+Latin:wdth,wght@75..100,400..800&family=Anek+Bangla:wdth,wght@75..100,400..800&family=Anek+Devanagari:wdth,wght@75..100,400..800&family=Anek+Gurmukhi:wdth,wght@75..100,400..800&family=Anek+Tamil:wdth,wght@75..100,400..800&family=Anek+Telugu:wdth,wght@75..100,400..800&family=Onest:wght@400..800&family=Vazirmatn:wght@400..800&display=swap" rel="stylesheet" />
    <link rel="stylesheet" href="tailwind.css?v=BUILD_ID" />
    <link rel="stylesheet" href="tokens.css?v=BUILD_ID" />
    <link rel="stylesheet" href="base.css?v=BUILD_ID" />
    <link rel="stylesheet" href="components.css?v=BUILD_ID" />
    <link rel="stylesheet" href="chapters.css?v=BUILD_ID" />
    <link rel="manifest" href="manifest.json" />
    <link rel="icon" type="image/svg+xml" href="favicon.svg" />
    <link rel="apple-touch-icon" href="icon-192.png" />
</head>
<body>
    <div id="app">
        <div class="boot" role="status" aria-live="polite">
            <p class="boot-mark">Ambrosia</p>
            <p class="boot-label">Food of the Gods</p>
        </div>
    </div>
    <script src="/study/rc-study-modal.js" defer></script>
    <script type="module">
      import init from "./rc-ambrosia-yew.js?v=BUILD_ID";
      init({ module_or_path: "./rc-ambrosia-yew_bg.wasm?v=BUILD_ID" });
    </script>
</body>
</html>
HTMLEOF
sed -i.bak "s/BUILD_ID/${BUILD_ID}/g" dist/index.html && rm dist/index.html.bak

echo "✅ Build complete!"
echo "Dist files:"
find dist -type f -exec ls -lh {} \; | sort -k9
