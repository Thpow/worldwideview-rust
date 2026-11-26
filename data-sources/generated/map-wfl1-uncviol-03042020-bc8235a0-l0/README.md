# Update for PA Shale Viewer 3/4/2020

WorldWideView Rust data-source package for `arcgis.bc8235a051ea.l0`.

ArcGIS FeatureServer layer 'UncViol_03042020' from 'Map_WFL1'. Update for PA Shale Viewer 3/4/2020

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bc8235a051ea40c789e552672b86fd86
- Service: https://services.arcgis.com/jDGuO8tYggdCCnUJ/arcgis/rest/services/Map_WFL1/FeatureServer
- Layer: `UncViol_03042020` (`esriGeometryPoint`)
- Owner: `FracTrackerAlliance`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
