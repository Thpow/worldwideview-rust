# Oslo Areas — oslo borders web

WorldWideView Rust data-source package for `arcgis.b63c9b62ce6d.l0`.

ArcGIS FeatureServer layer 'oslo_borders_web' from 'Oslo_Areas'. Polygon layer downloaded from Humanitarian Data Exchange of the areas of control in the West Bank as determined by the Oslo Accords.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b63c9b62ce6d48b8b17969f7d97bc289
- Service: https://services.arcgis.com/PreAgUje3h7wiyyM/arcgis/rest/services/Oslo_Areas/FeatureServer
- Layer: `oslo_borders_web` (`esriGeometryPolygon`)
- Owner: `CurleySp2018`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
