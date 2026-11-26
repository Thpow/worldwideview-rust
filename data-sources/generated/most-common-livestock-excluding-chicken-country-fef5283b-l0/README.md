# Most Common Livestock (excluding chicken) — Country

WorldWideView Rust data-source package for `arcgis.fef5283ba323.l0`.

ArcGIS FeatureServer layer 'Country' from 'Most Common Livestock (excluding chicken)'. This layer displays the number of livestock (pigs, sheep, goats, horses, buffalo, cattle, chicken, and ducks) in each country around the world. The default symbology does not include chickens.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fef5283ba3234ac488bf3c811ad25801
- Service: https://services1.arcgis.com/4yjifSiIG17X0gW4/arcgis/rest/services/LivestockByCountry/FeatureServer
- Layer: `Country` (`esriGeometryPolygon`)
- Owner: `esri_policy_maps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
