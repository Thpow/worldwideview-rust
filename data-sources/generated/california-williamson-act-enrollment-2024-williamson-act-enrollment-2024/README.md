# California Williamson Act Enrollment 2024

WorldWideView Rust data-source package for `arcgis.29dd1328c36a.l3`.

ArcGIS FeatureServer layer 'Williamson Act Enrollment 2024' from 'California Williamson Act Enrollment 2024'. This Feature Service depicts Williamson Act enrollment within the participating jurisdiction. Data is supplied by the participating jurisdiction and represents their most current submitted data for the year reflected in the title.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=29dd1328c36a467991a1a1ad8b1caefa
- Service: https://gis.conservation.ca.gov/server/rest/services/DLRP/CaliforniaWilliamsonActEnrollment_2024/FeatureServer
- Layer: `Williamson Act Enrollment 2024` (`esriGeometryPolygon`)
- Owner: `gis_cadoc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
