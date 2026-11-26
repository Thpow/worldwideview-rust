# Scotia Tracks 2021 — 1821S

WorldWideView Rust data-source package for `arcgis.3a65fad2c7ab.l0`.

ArcGIS FeatureServer layer '1821S' from 'Scotia Tracks 2021'. Feature layer showing point position data captured from the vessel GPS system in 2021. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3a65fad2c7ab498c9f6865a11d17b883
- Service: https://services5.arcgis.com/lxSAUdLBzqpQJnUP/arcgis/rest/services/Scotia2021/FeatureServer
- Layer: `1821S` (`esriGeometryPoint`)
- Owner: `ms.gis_MarineScotland`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
