# Wards 2019 vw — Copeland Wards LGBCE

WorldWideView Rust data-source package for `arcgis.5218e325172a.l0`.

ArcGIS FeatureServer layer 'Copeland_Wards_LGBCE' from 'Wards_2019_vw'. Ward Boundaries from April 2019, following Local Government Boundary Commission Review.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5218e325172a4a069d5d98c13caceb41
- Service: https://services8.arcgis.com/FOeNsIAoVWzxh1TN/arcgis/rest/services/Wards_2019_vw/FeatureServer
- Layer: `Copeland_Wards_LGBCE` (`esriGeometryPolygon`)
- Owner: `jbarwell@copeland.gov.uk_copelandbc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
