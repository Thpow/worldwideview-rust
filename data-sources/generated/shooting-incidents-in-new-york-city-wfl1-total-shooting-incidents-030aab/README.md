# Shooting Incidents in New York City — Total Shooting Incidents

WorldWideView Rust data-source package for `arcgis.030aab8ecf3f.l3`.

ArcGIS FeatureServer layer 'Total Shooting Incidents' from 'Shooting Incidents in New York City_WFL1'. This map visualizes information on shooting incidents in New York City between 2006 and 2020. Total shooting incidents, fatal shooting incidents resulting in the victim's death (murder) and the races of victims and perpetrators are included. The data was recorded by the New York City Police Department (NYPD) and published on NYC Open Data.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=030aab8ecf3f4b748020e22d2887ec11
- Service: https://services6.arcgis.com/thHUj7El8wX2Jm0o/arcgis/rest/services/Shooting_Incidents_in_New_York_City_WFL1/FeatureServer
- Layer: `Total Shooting Incidents` (`esriGeometryPoint`)
- Owner: `s31741_bht`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
