# Future Land Use Base — Highways

WorldWideView Rust data-source package for `arcgis.63c662ab1230.l7`.

ArcGIS FeatureServer layer 'Highways' from 'Future Land Use Base_WFL1'. These datasets illustrate the boundary of Municipal Plan Areas for the cities of Buckeye and Surprise; unincorporated lands in Maricopa County; Skyline and White Tank Mountains Regional Parks; and a limited Maricopa County transportation system. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=63c662ab12304bdc93242b1a83bb7df1
- Service: https://services7.arcgis.com/iEkS6Qv6dYmOkqot/arcgis/rest/services/Future_Land_Use_Base_WFL1/FeatureServer
- Layer: `Highways` (`esriGeometryPolyline`)
- Owner: `dwarnecke_wtmc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
