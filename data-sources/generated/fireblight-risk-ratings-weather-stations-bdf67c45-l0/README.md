# Fireblight Risk Ratings — Weather Stations

WorldWideView Rust data-source package for `arcgis.bdf67c45420f.l0`.

ArcGIS FeatureServer layer 'Weather Stations' from 'Fireblight_Risk_Ratings'. The Cougar Blight Model spreadsheet has built in expressions to calculate the level of infection risk. The risk levels are calculated using different scenarios which are based on the history or blight in the area. Risk levels are classified as low, caution, high, extreme.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bdf67c45420f40e4a7130dae25d96fde
- Service: https://services1.arcgis.com/pbmLC0kii9WWwA29/arcgis/rest/services/Fireblight_Risk_Ratings/FeatureServer
- Layer: `Weather Stations` (`esriGeometryPoint`)
- Owner: `danbihari`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
