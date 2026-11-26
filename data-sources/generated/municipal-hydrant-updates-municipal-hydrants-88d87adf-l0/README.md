# Municipal Hydrant Updates — Municipal Hydrants

WorldWideView Rust data-source package for `arcgis.88d87adfd9f7.l0`.

ArcGIS FeatureServer layer 'Municipal Hydrants' from 'Municipal Hydrant Updates'. A collection of fire hydrants owned by the Town of Longboat Key, City of Venice, City of North Port, Englewood Water District or other private water suppliers that fall outside of the Sarasota County Utilities Department maintenance area. This layer excludes the City of Sarasota hydrants and is updated once a year.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=88d87adfd9f74932a1bdb86f004e781b
- Service: https://services3.arcgis.com/icrWMv7eBkctFu1f/arcgis/rest/services/Municipal_Hydrant_Updates/FeatureServer
- Layer: `Municipal Hydrants` (`esriGeometryPoint`)
- Owner: `jgrimes@scgov.net`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
