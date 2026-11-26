# Geoglam Crop Monitor Map Layers — Disputed Borders

WorldWideView Rust data-source package for `arcgis.89fe31040861.l0`.

ArcGIS FeatureServer layer 'Disputed Borders' from 'GEOGLAM Crop Monitor Map Layers'. The latest boundaries from the GEOGLAM AMIS and Early Warning Crop Monitor reports

- ArcGIS item: https://www.arcgis.com/home/item.html?id=89fe3104086140b6a8ada51c5fab1475
- Service: https://services1.arcgis.com/qTQ6qYkHpxlu0G82/arcgis/rest/services/GEOGLAM_Crop_Monitor_Map_Layers/FeatureServer
- Layer: `Disputed Borders` (`esriGeometryPolygon`)
- Owner: `NASAHarvest_UofMD`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
