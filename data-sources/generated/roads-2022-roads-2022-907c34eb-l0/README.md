# Roads 2022

WorldWideView Rust data-source package for `arcgis.907c34eb9009.l0`.

ArcGIS FeatureServer layer 'Roads_2022' from 'Roads_2022'. Developed to geocode specific address locations, build upon road classification, link to external databases within Transportation and Works Department and provide fire and safety address matching for emergency calls.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=907c34eb900947a1adfea38c62c133fd
- Service: https://services7.arcgis.com/H9DyU85EnErZGhsY/arcgis/rest/services/Roads_2022/FeatureServer
- Layer: `Roads_2022` (`esriGeometryPolyline`)
- Owner: `mvos_Georgina`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
