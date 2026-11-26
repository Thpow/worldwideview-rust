# Energi og forbrug — Energiproduktionsoverskud p

WorldWideView Rust data-source package for `arcgis.f19106d5cc07.l0`.

ArcGIS FeatureServer layer 'Energiproduktionsoverskud_p' from 'Energi_og_forbrug'. Data omhandlende Energiproduktionsoverskud pr. station og forbrugsdækningsprocent pr. kommune. Fra database fra samarbejde med Dansk Energi.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f19106d5cc074d748cdac80f922f8002
- Service: https://services7.arcgis.com/an1TuZOdFp9M3PVx/arcgis/rest/services/Energi_og_forbrug/FeatureServer
- Layer: `Energiproduktionsoverskud_p` (`esriGeometryPoint`)
- Owner: `it_gis@energinet.dk`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
