# Hailstorm Paths in the U.S. — Hail Paths C

WorldWideView Rust data-source package for `arcgis.ecad3140dbbd.l0`.

ArcGIS FeatureServer layer 'Hail_Paths_C' from 'Hailstorm Paths in the U.S.'. This feature layer, utilizing data from the National Oceanic and Atmospheric Administration, displays hailstorm paths in the United States between 1955 and 2025. This layer is checked annually for updates. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ecad3140dbbd44f197c220b614eaed38
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/Hailstorm_Paths_in_the_US_1/FeatureServer
- Layer: `Hail_Paths_C` (`esriGeometryPolyline`)
- Owner: `Federal_User_Community`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
