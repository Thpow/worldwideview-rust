# Tropical Cyclone IRMA-17 — Adv33 pts

WorldWideView Rust data-source package for `arcgis.e4328e309efd.l0`.

ArcGIS FeatureServer layer 'Adv33_pts' from 'Tropical Cyclone IRMA-17 : Path and Wind Speed Zones'. This dataset illustrates the tropical cyclone IRMA-17 path with low, medium and strong wind impact zones observed and predicted at 7 September 2017.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e4328e309efd40a69abb8878c162c7cf
- Service: https://services8.arcgis.com/tPY1NaqA2ETpJ86A/arcgis/rest/services/Tropical_Cyclone_IRMA17__Path_and_Wind_Speed_Zones/FeatureServer
- Layer: `Adv33_pts` (`esriGeometryPoint`)
- Owner: `Caribbean_GeoPortal`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
