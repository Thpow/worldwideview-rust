# BASIN POLY

WorldWideView Rust data-source package for `arcgis.f6d65daf76ac.l0`.

ArcGIS FeatureServer layer 'BASIN_POLY' from 'BASIN_POLY'. The polygon features define the contributing drainage area for individual reservoirs, lakes, ponds and river and stream reaches in Connecticut. These are hydrologic land units where precipitation is collected. Rain falling in a basin may take two courses. It may both run over the land and quickly enter surface watercourses, or it may soak into the 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f6d65daf76ac4cff825085a2d79f5066
- Service: https://services2.arcgis.com/sAM6cEtLhQaR2pX6/arcgis/rest/services/BASIN_POLY/FeatureServer
- Layer: `BASIN_POLY` (`esriGeometryPolygon`)
- Owner: `ELBAO`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
