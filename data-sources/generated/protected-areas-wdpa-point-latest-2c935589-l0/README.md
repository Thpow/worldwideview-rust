# Protected Areas — WDPA point Latest

WorldWideView Rust data-source package for `arcgis.2c9355891777.l0`.

ArcGIS FeatureServer layer 'WDPA_point_Latest' from 'Protected Areas'. In an effort to protect Earth's biodiversity, a variety of groups have designated certain places as protected areas.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2c935589177742a683601cc61756a72b
- Service: https://services5.arcgis.com/Mj0hjvkNtV7NRhA7/arcgis/rest/services/WDPA_v0/FeatureServer
- Layer: `WDPA_point_Latest` (`esriGeometryMultipoint`)
- Owner: `mm.atlas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
