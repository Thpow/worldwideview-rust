# Panama Geology Multi-Layer — Puntos Tectónico

WorldWideView Rust data-source package for `arcgis.343419d1aca4.l0`.

ArcGIS FeatureServer layer 'Puntos Tectónico' from 'Panama Geology Multi-Layer'. This layer features the known geology of the Republic of Panama and includes geologic polygons and structural elements, prepared as a digital GIS multi-layer for analysis and mapping.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=343419d1aca4452585e47eb7f4d012de
- Service: https://services2.arcgis.com/HRY6x8qt5qjGnAA9/arcgis/rest/services/Geologia_Panama/FeatureServer
- Layer: `Puntos Tectónico` (`esriGeometryPoint`)
- Owner: `stridataportal`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
