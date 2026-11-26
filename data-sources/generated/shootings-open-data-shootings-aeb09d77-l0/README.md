# Shootings Open Data — Shootings

WorldWideView Rust data-source package for `arcgis.aeb09d779122.l0`.

ArcGIS FeatureServer layer 'Shootings' from 'Shootings Open Data'. A shooting refers to a criminal incident where the victim(s) or property was reported to have been shot or shot at with a firearm and refers to an incident where the investigation supported that credible physical evidence or witness testimony existed that one or more projectiles were discharged from a firearm. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=aeb09d77912246139014516c8eeefcd9
- Service: https://services7.arcgis.com/2vhcNzw0NfUwAD3d/arcgis/rest/services/Shootings_Open_Data/FeatureServer
- Layer: `Shootings` (`esriGeometryPoint`)
- Owner: `OttawaPoliceService`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
