# Panama Meteorological and Hydrological Stations — ETESA Weather Stations

WorldWideView Rust data-source package for `arcgis.325e3d9d8c07.l0`.

ArcGIS FeatureServer layer 'ETESA Weather Stations' from 'Panama Meteorological and Hydrological Stations'. This layer features comprehensive data on major meteorological and hydrological stations across Panama, managed by various institutions including ETESA, ACP, and STRI, supporting environmental and climate research.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=325e3d9d8c07470091af656efa716332
- Service: https://services2.arcgis.com/HRY6x8qt5qjGnAA9/arcgis/rest/services/Estaciones_Metereologicas_Panama/FeatureServer
- Layer: `ETESA Weather Stations` (`esriGeometryPoint`)
- Owner: `stridataportal`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
