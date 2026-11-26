# Trails — Trail Features

WorldWideView Rust data-source package for `arcgis.00e0f163a55c.l0`.

ArcGIS FeatureServer layer 'Trail Features' from 'Trails'. Trail system and points of interest in Woolwich Township.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=00e0f163a55c4f6fb8391f9a04c392bc
- Service: https://services.arcgis.com/ExP11I9o3OS7Krz9/arcgis/rest/services/Trails/FeatureServer
- Layer: `Trail Features` (`esriGeometryPoint`)
- Owner: `latkinson_tow`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
