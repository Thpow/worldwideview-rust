# OGC DP2021 RedRiver — main waterway weir

WorldWideView Rust data-source package for `arcgis.e2e40d8d1f7b.l0`.

ArcGIS FeatureServer layer 'main_waterway_weir' from 'OGC_DP2021_RedRiver'. Published from Geopackages provided by Dean Hintz @ Safe Software https://gitlab.ogc.org/ogc/disaster-pilot-2021/-/blob/main/data/scenarios/floods/Red_River_Basin_OSM.gpkg

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e2e40d8d1f7b4d9aa0f67e91dbb7f529
- Service: https://services8.arcgis.com/QQGMu3AgoCvivmaQ/arcgis/rest/services/OGC_DP2021_RedRiver/FeatureServer
- Layer: `main_waterway_weir` (`esriGeometryPoint`)
- Owner: `amartin_usnsdi`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
