# ucsc evcharginsgtations — EV Charging Stations

WorldWideView Rust data-source package for `arcgis.421511c93422.l0`.

ArcGIS FeatureServer layer 'EV_Charging_Stations' from 'ucsc_evcharginsgtations'. use this layer for campus web map

- ArcGIS item: https://www.arcgis.com/home/item.html?id=421511c9342249b7a632ce4e71beacca
- Service: https://services3.arcgis.com/21H3muniXm83m5hZ/arcgis/rest/services/ucsc_evcharginsgtations/FeatureServer
- Layer: `EV_Charging_Stations` (`esriGeometryPoint`)
- Owner: `acheng31_UCSC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
