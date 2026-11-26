# PA basins and plays — PA Shale Plays

WorldWideView Rust data-source package for `arcgis.03f1f3815682.l0`.

ArcGIS FeatureServer layer 'PA Shale Plays' from 'PA_basins_and_plays'. Shale basins and shale plays layers from the US Energy Information Administration (EIA), clipped to the boundary of Pennsylvania.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=03f1f38156824ec8b64ff81ae37ddaf2
- Service: https://services.arcgis.com/jDGuO8tYggdCCnUJ/arcgis/rest/services/PA_basins_and_plays/FeatureServer
- Layer: `PA Shale Plays` (`esriGeometryPolygon`)
- Owner: `FracTrackerAlliance`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
