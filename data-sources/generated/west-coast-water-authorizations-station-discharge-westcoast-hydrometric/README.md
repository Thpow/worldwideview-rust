# West Coast Water Authorizations Station Discharge — WestCoast Hydrometric Stations

WorldWideView Rust data-source package for `arcgis.38ad2f83958d.l0`.

ArcGIS FeatureServer layer 'WestCoast_Hydrometric_Stations' from 'West Coast Water Authorizations Station Discharge'. Hydrometric data for the stations maintained by west coast water authorizations. Values are updated with field measurements collected throughout the core drought season. There is a link to the data source which is the AQUARIUS web map which houses real-time charts of discharge stations throughout the province. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=38ad2f83958d47099e53e351fe435866
- Service: https://services1.arcgis.com/xeMpV7tU1t4KD3Ei/arcgis/rest/services/WestCoast_Hydrometric_Stations/FeatureServer
- Layer: `WestCoast_Hydrometric_Stations` (`esriGeometryPoint`)
- Owner: `EM.Drought`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
