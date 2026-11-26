# Diadromous Fish (Feature Service) — Sampling Stations

WorldWideView Rust data-source package for `arcgis.54409b26fbf0.l0`.

ArcGIS FeatureServer layer 'Sampling Stations' from 'Diadromous Fish (Feature Service)'. Diadromous fish passageways, impediments, habitat, species presence and sampling stations along coastal rivers and in lakes and ponds. Feature service by MassGIS.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=54409b26fbf0454490879225ca0f39a6
- Service: https://arcgisserver.digital.mass.gov/arcgisserver/rest/services/AGOL/DiadromousFish/FeatureServer
- Layer: `Sampling Stations` (`esriGeometryPoint`)
- Owner: `MassGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
