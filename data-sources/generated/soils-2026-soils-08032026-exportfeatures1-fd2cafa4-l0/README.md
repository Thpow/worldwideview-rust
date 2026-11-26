# Soils 2026

WorldWideView Rust data-source package for `arcgis.fd2cafa4ef2e.l0`.

ArcGIS FeatureServer layer 'Soils_08032026_ExportFeatures1' from 'Soils 2026 '. Soil map units and related rating information for a localized area in Summit County . The service includes a polygon soil layer and a companion soil rates table for planning and interpretation.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fd2cafa4ef2e4ce7bf3ae8a72915688d
- Service: https://services3.arcgis.com/3Ukh5HzAdI6WZ3KP/arcgis/rest/services/Soils_2026_WFL1/FeatureServer
- Layer: `Soils_08032026_ExportFeatures1` (`esriGeometryPolygon`)
- Owner: `gdurrant_sc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
