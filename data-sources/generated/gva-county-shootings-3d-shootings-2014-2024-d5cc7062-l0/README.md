# GVA County Shootings 3D

WorldWideView Rust data-source package for `arcgis.d5cc7062518a.l0`.

ArcGIS FeatureServer layer 'Shootings 2014-2024' from 'GVA County Shootings 3D'. Shootings for counties in MD and VA and wards in DC from 2014-2024

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d5cc7062518a408aa6ebddb89d986294
- Service: https://services1.arcgis.com/qTQ6qYkHpxlu0G82/arcgis/rest/services/GVA_County_Shootings_3D_2_WFL1/FeatureServer
- Layer: `Shootings 2014-2024` (`esriGeometryPolygon`)
- Owner: `jobrienQ`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
