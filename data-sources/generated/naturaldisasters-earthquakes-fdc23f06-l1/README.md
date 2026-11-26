# Natural Disasters — Earthquakes (esripress gtkwebgis4)

WorldWideView Rust data-source package for `arcgis.fdc23f065fe9.l1`.

ArcGIS FeatureServer layer 'Earthquakes' from 'NaturalDisasters'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fdc23f065fe94d7693c70c01f27e5f66
- Service: https://services2.arcgis.com/j80Jz20at6Bi0thr/arcgis/rest/services/NaturalDisasters/FeatureServer
- Layer: `Earthquakes` (`esriGeometryPoint`)
- Owner: `esripress_gtkwebgis4`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
