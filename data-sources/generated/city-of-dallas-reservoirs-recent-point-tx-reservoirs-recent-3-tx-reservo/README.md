# City of Dallas Reservoirs - Recent Point — TX Reservoirs Recent POINT

WorldWideView Rust data-source package for `arcgis.c64b030df0ed.l14`.

ArcGIS FeatureServer layer 'TX_RESERVOIRS_RECENT (3):TX_RESERVOIRS_RECENT_POINT' from 'City of Dallas Reservoirs - Recent Point'. This layer compiles data from Texas Water Development Board maintained recent reservoir condition data available in AGOL and filtered to the reservoirs/lakes that the DWU uses as its source of waters.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c64b030df0ed4c039b2b6def348e8f65
- Service: https://services2.arcgis.com/rwnOSbfKSwyTBcwN/arcgis/rest/services/COD_RESERVOIRS_RECENT_POINT_2/FeatureServer
- Layer: `TX_RESERVOIRS_RECENT (3):TX_RESERVOIRS_RECENT_POINT` (`esriGeometryPoint`)
- Owner: `pradeep.adhikari@dallascityhall.com_DallasGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
