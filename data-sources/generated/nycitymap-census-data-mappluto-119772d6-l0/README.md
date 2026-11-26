# NYCityMap - Census Data — Mappluto

WorldWideView Rust data-source package for `arcgis.119772d6369a.l0`.

ArcGIS FeatureServer layer 'MAPPLUTO' from 'NYCityMap - Census Data'. MapPLUTO contains extensive land use and geographic data at the tax lot level. MapPLUTO has over seventy data fields containing three basic types of data: tax lot characteristics, building characteristics, and geographic/political/administrative districts. This version is clipped to the shoreline and does not contain lots completely or partially un

- ArcGIS item: https://www.arcgis.com/home/item.html?id=119772d6369a48d89b66a27c2a392be3
- Service: https://services6.arcgis.com/yG5s3afENB5iO9fj/arcgis/rest/services/MapPLUTO_View/FeatureServer
- Layer: `MAPPLUTO` (`esriGeometryPolygon`)
- Owner: `kgathers@oti.nyc.gov_nyc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
