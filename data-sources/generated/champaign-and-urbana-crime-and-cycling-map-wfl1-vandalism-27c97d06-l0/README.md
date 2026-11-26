# Champaign and Urbana Crime and Cycling Map — Vandalism

WorldWideView Rust data-source package for `arcgis.27c97d06b9be.l0`.

ArcGIS FeatureServer layer 'Vandalism' from 'Champaign and Urbana Crime and Cycling Map_WFL1'. This map is overlaid by two databases, crime and cycling. The crime data shown is based on the months of January and February 2022. The bike data shown is a summary of all bike routes throughout the Champaign and Urbana Area. The goal of the map is to show whether or not the bike routes throughout the area move through areas that have higher crime 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=27c97d06b9be45449fae502e2eff7ce3
- Service: https://services1.arcgis.com/S5SM2YSs0U0ExUMs/arcgis/rest/services/Champaign_and_Urbana_Crime_and_Cycling_Map_WFL1/FeatureServer
- Layer: `Vandalism` (`esriGeometryPoint`)
- Owner: `53007`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
