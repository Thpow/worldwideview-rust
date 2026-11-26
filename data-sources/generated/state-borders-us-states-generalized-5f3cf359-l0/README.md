# State Borders — US States Generalized

WorldWideView Rust data-source package for `arcgis.5f3cf3598dcf.l0`.

ArcGIS FeatureServer layer 'US_States_Generalized' from 'State_Borders'. US State Borders

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5f3cf3598dcf4be6869aad1378e5cec1
- Service: https://services2.arcgis.com/e0g9Bn7svpwwjKVO/arcgis/rest/services/State_Borders/FeatureServer
- Layer: `US_States_Generalized` (`esriGeometryPolygon`)
- Owner: `mribant_GeographyDept`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
