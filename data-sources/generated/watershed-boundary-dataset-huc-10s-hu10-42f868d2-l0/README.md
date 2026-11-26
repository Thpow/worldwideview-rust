# Watershed Boundary Dataset HUC 10s — HU10

WorldWideView Rust data-source package for `arcgis.42f868d26978.l0`.

ArcGIS FeatureServer layer 'HU10' from 'Watershed Boundary Dataset HUC 10s'. The Watershed Boundary Dataset (WBD) is the official set of seamless hydrologic basins in the United States. It is a companion dataset to the National Hydrology Dataset (NHD). WBD is produced and updated by the US Geological Survey (USGS) and esri updates this layer annually. (Retiring)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=42f868d269784624b0a2df9757c34abb
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/Watershed_Boundary_Dataset_HUC_10s/FeatureServer
- Layer: `HU10` (`esriGeometryPolygon`)
- Owner: `esri_environment`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
