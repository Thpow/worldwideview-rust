# CORA-GEC Maximum Water Level Elevation Nodes — CORA 1 MaxElev 500m Extent

WorldWideView Rust data-source package for `arcgis.5820158d0f63.l1`.

ArcGIS FeatureServer layer 'CORA_V1_1_MaxElev_500m_Extent' from 'CORA-GEC Maximum Water Level Elevation Nodes'. These points represent the nodal location of the NOAA Hurricane Surge on Demand Forecast System (HSOFS) triangular mesh used within ADCIRC for the Coastal Ocean ReAnalysis (CORA) Gulf, East Coast and Caribbean (GEC) modeling effort. These nodes have been assigned values determined to be the maximum observed water levels throughout the reanalysis pe

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5820158d0f63436a9cfff56cc4050add
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/CORA_GEC_Maximum_Water_Level_Elevation_Nodes/FeatureServer
- Layer: `CORA_V1_1_MaxElev_500m_Extent` (`esriGeometryPoint`)
- Owner: `SLR_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
