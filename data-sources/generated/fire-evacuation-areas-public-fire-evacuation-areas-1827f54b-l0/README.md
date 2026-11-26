# Fire Evacuation Areas Public — Fire Evacuation Areas

WorldWideView Rust data-source package for `arcgis.1827f54b7099.l0`.

ArcGIS FeatureServer layer 'Fire_Evacuation_Areas' from 'Fire_Evacuation_Areas_Public'. Wildfire evacuation areas per Monterey County Office of Emergency Services. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1827f54b70994940a44c6f017a79cbf4
- Service: https://services2.arcgis.com/nOGTdfb4kF4dZljH/arcgis/rest/services/Fire_Evacuation_Areas2_Public/FeatureServer
- Layer: `Fire_Evacuation_Areas` (`esriGeometryPolygon`)
- Owner: `GISAdmin_MontereyCo`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
