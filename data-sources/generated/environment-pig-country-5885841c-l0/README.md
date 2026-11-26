# environment pig — Country

WorldWideView Rust data-source package for `arcgis.5885841c1967.l0`.

ArcGIS FeatureServer layer 'Country' from 'environment_pig'. This layer displays the number of livestock (pigs, sheep, goats, horses, buffalo, cattle, chicken, and ducks) in each country. The default symbology does not include chickens.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5885841c19674ae884b5f30b708db72b
- Service: https://services1.arcgis.com/4yjifSiIG17X0gW4/arcgis/rest/services/LivestockByCountry/FeatureServer
- Layer: `Country` (`esriGeometryPolygon`)
- Owner: `annanusca_UPenn`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
