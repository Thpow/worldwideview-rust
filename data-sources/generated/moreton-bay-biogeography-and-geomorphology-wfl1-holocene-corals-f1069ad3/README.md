# Moreton Bay Biogeography and Geomorphology — Holocene corals

WorldWideView Rust data-source package for `arcgis.f1069ad30fd1.l0`.

ArcGIS FeatureServer layer 'Holocene_corals' from 'Moreton Bay Biogeography and Geomorphology_WFL1'. This map contains data on the location of seagrasses, corals, and mangroves in Moreton Bay as well as topegraphic and bathymetric data and the ages of past Holocene reefs.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f1069ad30fd1461c91ce64de6754fe7c
- Service: https://services1.arcgis.com/0BLakgVcDpWpuh4i/arcgis/rest/services/Moreton_Bay_Biogeography_and_Geomorphology_WFL1/FeatureServer
- Layer: `Holocene_corals` (`esriGeometryPoint`)
- Owner: `uqdharr9_UQmaps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
