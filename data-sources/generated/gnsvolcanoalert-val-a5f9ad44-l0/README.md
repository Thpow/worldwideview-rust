# GNS Volcano Alert — val

WorldWideView Rust data-source package for `arcgis.a5f9ad44c4c2.l0`.

ArcGIS FeatureServer layer 'val' from 'GNSVolcanoAlert'. Live dataset of the status of New Zealand Volcanoes from GeoNet.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a5f9ad44c4c24133b0ff2632838bb0f0
- Service: https://services.arcgis.com/XTtANUDT8Va4DLwI/arcgis/rest/services/GNSVolcanoAlert/FeatureServer
- Layer: `val` (`esriGeometryPoint`)
- Owner: `eaglegis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
