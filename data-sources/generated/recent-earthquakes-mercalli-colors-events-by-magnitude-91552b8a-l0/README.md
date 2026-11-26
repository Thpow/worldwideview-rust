# Recent Earthquakes - Mercalli Colors — Events by Magnitude

WorldWideView Rust data-source package for `arcgis.91552b8ab4a4.l0`.

ArcGIS FeatureServer layer 'Events by Magnitude' from 'Recent Earthquakes - Mercalli Colors'. This service presents recent earthquake information from the USGS Prompt Assessment of Global Earthquakes for Response (PAGER) program. The shake map includes the official USGS Mercalli Intensity Scale colors. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=91552b8ab4a44d40af27cb79444d40b0
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/USGS_Seismic_Data_v1/FeatureServer
- Layer: `Events by Magnitude` (`esriGeometryPoint`)
- Owner: `esri_observations`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
