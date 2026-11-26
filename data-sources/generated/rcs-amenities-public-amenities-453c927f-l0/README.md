# RCS Amenities Public — Amenities

WorldWideView Rust data-source package for `arcgis.453c927fd23c.l0`.

ArcGIS FeatureServer layer 'Amenities' from 'RCS_Amenities_PUBLIC'. This layer is used to share the amenities conditions of the Rideau Canal Skateway with the Public.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=453c927fd23c49c598b6375d9bd9f1de
- Service: https://services2.arcgis.com/WLyMuW006nKOfa5Z/arcgis/rest/services/RCS_Amenities_PUBLIC/FeatureServer
- Layer: `Amenities` (`esriGeometryPoint`)
- Owner: `NCC_CCN`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
