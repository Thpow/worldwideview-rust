# Cromarty Features — Agriculture

WorldWideView Rust data-source package for `arcgis.8b14814372cf.l0`.

ArcGIS FeatureServer layer 'Agriculture' from 'Cromarty Features'. Feautres mapped by stakeholders at workshops 1 and 2 of the Sea the Value project

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8b14814372cf497dafc45a9ee9b408b3
- Service: https://services8.arcgis.com/BuDSiwZVG3gNaQUz/arcgis/rest/services/Cromarty_Features/FeatureServer
- Layer: `Agriculture` (`esriGeometryPolygon`)
- Owner: `kate.gormley_abdn`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
