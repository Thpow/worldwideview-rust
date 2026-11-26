# Crop Types SoCal 2022 — Crop Types SoCal 2021

WorldWideView Rust data-source package for `arcgis.0d055618ed3f.l0`.

ArcGIS FeatureServer layer 'Crop_Types_SoCal_2021' from 'Crop_Types_SoCal_2022'. This layer shows crop types by polygon in Southern California as of 2022. It was clipped from the State-Wide layer found at https://www.landiq.com/land-use-mapping. This item is being used in the SoCal Earth Fire Dashboard (https://www.arcgis.com/apps/dashboards/3fbfccf1757b4159b2bf64e4d2c8cca5).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0d055618ed3f4dcbbf54f71fe7409490
- Service: https://services.arcgis.com/hVnyNvwbpFFPDV5j/arcgis/rest/services/Crop_Types_SoCal_2022/FeatureServer
- Layer: `Crop_Types_SoCal_2021` (`esriGeometryPolygon`)
- Owner: `susanp@pitzer.edu_claremont`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
