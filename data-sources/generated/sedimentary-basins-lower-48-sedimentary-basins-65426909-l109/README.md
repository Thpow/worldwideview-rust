# Sedimentary Basins: Lower 48 Sedimentary Basins

WorldWideView Rust data-source package for `arcgis.6542690951ca.l109`.

ArcGIS FeatureServer layer 'Lower 48 Sedimentary Basins' from 'Sedimentary Basins'. Sedimentary basins associated with the EIA shale plays as of February 2024. Sedimentary basin which do not have shale plays as of publication date are not included in this file. Sources for the basins include the US Geological Survey, DrillingInfo Inc., and state agencies such as the WY Geological Survey.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6542690951ca45f2a3c23a4325153d7d
- Service: https://services7.arcgis.com/FGr1D95XCGALKXqM/arcgis/rest/services/SedimentaryBasins_US_EIA/FeatureServer
- Layer: `Lower 48 Sedimentary Basins` (`esriGeometryPolygon`)
- Owner: `EIA.gov`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
