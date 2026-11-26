# Panama Health Institutions — Instalaciones Salud

WorldWideView Rust data-source package for `arcgis.2756b65e65cc.l0`.

ArcGIS FeatureServer layer 'Instalaciones Salud' from 'Panama Health Institutions'. This layer features the locations of the main public and private health institutions in Panama. It includes health centers, clinics, pharmacies and hospitals.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2756b65e65cc4fdc85470832a6c3e48f
- Service: https://services2.arcgis.com/HRY6x8qt5qjGnAA9/arcgis/rest/services/Instalaciones_de_Salud/FeatureServer
- Layer: `Instalaciones Salud` (`esriGeometryPoint`)
- Owner: `stridataportal`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
