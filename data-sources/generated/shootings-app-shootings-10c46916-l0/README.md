# Shootings App — Shootings

WorldWideView Rust data-source package for `arcgis.10c469165cf1.l0`.

ArcGIS FeatureServer layer 'Shootings' from 'Shootings App'. This dataset contains shooting occurrences from 2018–2025.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=10c469165cf142198cf80f0bdf021393
- Service: https://services7.arcgis.com/2vhcNzw0NfUwAD3d/arcgis/rest/services/Shootings_Open_Data_App/FeatureServer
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
