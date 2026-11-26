# track points

WorldWideView Rust data-source package for `arcgis.203b346ac5d0.l0`.

ArcGIS FeatureServer layer 'track_points' from 'Hagibis_best_track_20191013'. Hagibis best track (updated until Oct 13, 2019)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=203b346ac5d046cfa0f60b1c805b0734
- Service: https://services6.arcgis.com/BbzcCebSgzxM0wI4/arcgis/rest/services/track/FeatureServer
- Layer: `track_points` (`esriGeometryPoint`)
- Owner: `erickmas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
