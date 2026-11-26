# Site Suitability Refugee Resettlement WFL — Communities

WorldWideView Rust data-source package for `arcgis.59f2cdb14274.l0`.

ArcGIS FeatureServer layer 'Communities' from 'Site_Suitability_Refugee_Resettlement_WFL'. Site suitability analysis of the State of Delaware for suitable locations to look for Refugee housing across the state. Analysis was done using the weighted overlay analysis tool, and uses crime rates, median income, renter occupancy, and distance to bus stops and grocery stores as input data. Dark red areas indicate the least suitable areas, and d

- ArcGIS item: https://www.arcgis.com/home/item.html?id=59f2cdb142744b30bf88d838ae6ee324
- Service: https://services.arcgis.com/DCPX1PuggGH4Tici/arcgis/rest/services/Site_Suitability_Refugee_Resettlement_WFL/FeatureServer
- Layer: `Communities` (`esriGeometryPolygon`)
- Owner: `nthayer_udel`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
