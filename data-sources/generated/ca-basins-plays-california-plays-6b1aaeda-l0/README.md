# CA basins plays — California Plays

WorldWideView Rust data-source package for `arcgis.6b1aaedaa0dd.l0`.

ArcGIS FeatureServer layer 'California_Plays' from 'CA_basins_plays'. Shale basins and shale plays from the Energy Information Administration (EIA), restricted to California.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6b1aaedaa0dd44d9b12e3238130f69c5
- Service: https://services.arcgis.com/jDGuO8tYggdCCnUJ/arcgis/rest/services/CA_basins_plays/FeatureServer
- Layer: `California_Plays` (`esriGeometryPolygon`)
- Owner: `FracTrackerAlliance`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
