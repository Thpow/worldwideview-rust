# Avalanche Ratings by Center

WorldWideView Rust data-source package for `arcgis.aef3a8f7918c.l0`.

ArcGIS FeatureServer layer 'Avalanche Ratings by Center' from 'Avalanche Ratings by Center'. Polygon features showing avalanche rating areas, danger levels, and seasonal travel guidance for centers across the United States. Current primary use case is the Natural Hazard Inventory Web Map.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=aef3a8f7918c4043a0640fc657b5e6cd
- Service: https://services6.arcgis.com/KaHXE9OkiB9e63uE/arcgis/rest/services/AvalancheRating/FeatureServer
- Layer: `Avalanche Ratings by Center` (`esriGeometryPolygon`)
- Owner: `austin.beck_utah_em`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
