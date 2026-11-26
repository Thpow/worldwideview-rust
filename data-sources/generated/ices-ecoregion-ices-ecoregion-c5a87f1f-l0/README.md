# ICES EcoRegion

WorldWideView Rust data-source package for `arcgis.c5a87f1fd748.l0`.

ArcGIS FeatureServer layer 'ICES_EcoRegion' from 'ICES EcoRegion'. International Council Exploration of the Seas (ICES) 'eco region' boundaries represent a reporting unit under ICES. ICES reporting area is divided into 17 marine regions based on ecosystem. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c5a87f1fd74847f19e4fa14d01cf8e8a
- Service: https://services-eu1.arcgis.com/2zdLB7oo67wV4Ezg/arcgis/rest/services/ICES_EcoRegion/FeatureServer
- Layer: `ICES_EcoRegion` (`esriGeometryPolygon`)
- Owner: `ecunningham@marine.ie_ie_marine`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
