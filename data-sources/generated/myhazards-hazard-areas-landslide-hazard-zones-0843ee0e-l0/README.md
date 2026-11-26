# MyHazards Hazard Areas — Landslide Hazard Zones

WorldWideView Rust data-source package for `arcgis.0843ee0e93fe.l0`.

ArcGIS FeatureServer layer 'Landslide Hazard Zones' from 'MyHazards Hazard Areas'. The MyHazards Hazard Areas feature service provides all of the natural hazard layers that are used in the MyHazards 2.0 application. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0843ee0e93fe4dc39ab2be4bc4ec020c
- Service: https://services.arcgis.com/BLN4oKB0N1YSgvY8/arcgis/rest/services/MyHazards_Hazard_Areas/FeatureServer
- Layer: `Landslide Hazard Zones` (`esriGeometryPolygon`)
- Owner: `SHMP_DM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
