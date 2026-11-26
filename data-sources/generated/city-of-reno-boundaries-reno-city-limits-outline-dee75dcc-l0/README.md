# City of Reno Boundaries — Reno City Limits Outline

WorldWideView Rust data-source package for `arcgis.dee75dcc493a.l0`.

ArcGIS FeatureServer layer 'Reno City Limits Outline' from 'City of Reno Boundaries'. City of Reno NV map with City Limits, Council Ward Boundaries, and Reno Sphere of Influence.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dee75dcc493a465d8f21f6b50db1d34b
- Service: https://services5.arcgis.com/RjM4BJrv5ZkqP4XC/arcgis/rest/services/CityofRenoBoundaries/FeatureServer
- Layer: `Reno City Limits Outline` (`esriGeometryPolygon`)
- Owner: `friedlandere_cityofreno`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
