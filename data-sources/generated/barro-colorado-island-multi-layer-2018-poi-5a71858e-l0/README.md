# Barro Colorado Island Multi-Layer - 2018 — POI

WorldWideView Rust data-source package for `arcgis.5a71858ecd44.l0`.

ArcGIS FeatureServer layer 'POI' from 'Barro Colorado Island Multi-Layer - 2018'. This layer features, among other elements, trails, points of interest, restricted areas and buildings on Barro Colorado Island.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5a71858ecd444678898e1fb7ab514fee
- Service: https://services2.arcgis.com/HRY6x8qt5qjGnAA9/arcgis/rest/services/BCI_Trails/FeatureServer
- Layer: `POI` (`esriGeometryPoint`)
- Owner: `stridataportal`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
