#!/bin/bash

CRATES=("flash-cache-core" "flash-cache-protocol" "flash-cache-storage" "flash-cache-exec" "flash-cache-net" "flash-cache-server" "flash-cache-cli" "flash-cache-bench")

for CRATE in "${CRATES[@]}"; do
    echo "🚀 Publishing $CRATE..."
    cargo publish -p $CRATE
    
    echo "⏳ Waiting 45 seconds for crates.io rate limits..."
    sleep 45
done

echo "✅ All crates published successfully!"