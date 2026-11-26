# NZTA Traffic Camera's — nzta cameras 0

WorldWideView Rust data-source package for `arcgis.bfd6920167a6.l0`.

ArcGIS FeatureServer layer 'nzta_cameras_0' from 'NZTA Traffic Camera's'. This layer shows all the live traffic cameras from NZTA. This is a prototype layer.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bfd6920167a6491786a6a8729fa53e42
- Service: https://services.arcgis.com/XTtANUDT8Va4DLwI/arcgis/rest/services/LiveCamerasNZTA_Public_View/FeatureServer
- Layer: `nzta_cameras_0` (`esriGeometryPoint`)
- Owner: `eaglegis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
