# Streets

WorldWideView Rust data-source package for `arcgis.626b38b5ebed.l0`.

ArcGIS FeatureServer layer 'Streets' from 'Streets'. Developed to geocode specific address locations, build upon road classification, link to external databases within Transportation and Works Department and provide fire and safety address matching for emergency calls.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=626b38b5ebed481ea769efdba01196df
- Service: https://services1.arcgis.com/yIQ9Pn6suWK4pNeH/arcgis/rest/services/Streets/FeatureServer
- Layer: `Streets` (`esriGeometryPolyline`)
- Owner: `kingarcgisonline`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
