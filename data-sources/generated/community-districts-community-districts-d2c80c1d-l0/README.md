# Community Districts: Community Districts

WorldWideView Rust data-source package for `arcgis.d2c80c1d2de2.l0`.

ArcGIS FeatureServer layer 'Community Districts' from 'Community Districts'. Community District is a fixed boundary within Calgary, created by and for the Corporation and designated with a Community Name (Community District Names) and a three letter code (Community District Codes). 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d2c80c1d2de24ad4bfa64a2f267f69f8
- Service: https://services1.arcgis.com/AVP60cs0Q9PEA8rH/arcgis/rest/services/Community_Districts/FeatureServer
- Layer: `Community Districts` (`esriGeometryPolygon`)
- Owner: `calgary.ca`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
