# Texas Paddling Trails — Texas Paddling Trail Points

WorldWideView Rust data-source package for `arcgis.c39b0307c8df.l0`.

ArcGIS FeatureServer layer 'Texas_Paddling_Trail_Points' from 'Texas Paddling Trails Feature Layer'. Texas Paddling Trails Access Points, GPS Points, Texas Paddling Trail lines.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c39b0307c8df42b3a1f48292121897bf
- Service: https://services1.arcgis.com/1mtXwieMId59thmg/arcgis/rest/services/Texas_Paddling_Trails_Feature_Layer/FeatureServer
- Layer: `Texas_Paddling_Trail_Points` (`esriGeometryPoint`)
- Owner: `TPWD_InlandFisheries`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
