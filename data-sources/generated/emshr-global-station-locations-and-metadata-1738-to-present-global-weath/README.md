# EMSHR Global Station Locations and Metadata 1738 to Present — Global Weather Station History

WorldWideView Rust data-source package for `arcgis.1caebdcc34b7.l0`.

ArcGIS FeatureServer layer 'Global Weather Station History' from 'EMSHR Global Station Locations and Metadata 1738 to Present'. This layer contains current and historic locations and metadata for global weather stations from the Enhanced Station History Report by NOAA NCEI.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1caebdcc34b74ccba8826413ad1a6cb4
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/EMSHR_Stations_Locations_Metadata/FeatureServer
- Layer: `Global Weather Station History` (`esriGeometryPoint`)
- Owner: `esri_observations`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
