# Tsunami Evacuation Zones

WorldWideView Rust data-source package for `arcgis.4f65ccb3d269.l0`.

ArcGIS FeatureServer layer 'Tsunami Evacuation Zones' from 'Tsunami Evacuation Zones'. Raw Tsunami Evacuation Zones for the area south of Himitangi to south of the Waikawa Stream based on a LiDAR derived DEM supplied by Horizons. The zones were derived using a GIS method implementing attenuation relationships for land, harbours and rivers. The DEM was supplied at 1 m resolution and resampled to 10 m, and offshore areas defined using 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4f65ccb3d2694ede9f997805c1a9e5e8
- Service: https://services1.arcgis.com/VuN78wcRdq1Oj69W/arcgis/rest/services/Tsunami_Evacuation_Zones/FeatureServer
- Layer: `Tsunami Evacuation Zones` (`esriGeometryPolygon`)
- Owner: `STEFFERT_HorizonsRC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
