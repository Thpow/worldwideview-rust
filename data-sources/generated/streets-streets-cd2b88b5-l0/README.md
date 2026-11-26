# Streets (dansnohomish)

WorldWideView Rust data-source package for `arcgis.cd2b88b526ba.l0`.

ArcGIS FeatureServer layer 'Streets' from 'Streets'. This dataset represents road centerlines (RCLs) for all named streets and private driveways in Snohomish County for use in the Washington State Next Generation 911 (NG911) program to support emergency call routing.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cd2b88b526ba45e4b882fbf19d1bb04e
- Service: https://services9.arcgis.com/hUiJ0kKwHN6Cf0DY/arcgis/rest/services/Streets/FeatureServer
- Layer: `Streets` (`esriGeometryPolyline`)
- Owner: `dansnohomish`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
