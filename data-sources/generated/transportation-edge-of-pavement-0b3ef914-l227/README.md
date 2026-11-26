# Transportation — Edge of Pavement

WorldWideView Rust data-source package for `arcgis.0b3ef9148632.l227`.

ArcGIS FeatureServer layer 'Edge of Pavement' from 'Transportation'. Transportation Data for McAlester

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0b3ef91486324f91b2612d36dc4edee2
- Service: https://services3.arcgis.com/vS6jO1qrSVqdHIdf/arcgis/rest/services/Transportation/FeatureServer
- Layer: `Edge of Pavement` (`esriGeometryPolyline`)
- Owner: `william.smedley`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
