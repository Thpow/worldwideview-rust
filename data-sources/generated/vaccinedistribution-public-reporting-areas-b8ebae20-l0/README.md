# Vaccine Distribution public — Reporting Areas

WorldWideView Rust data-source package for `arcgis.b8ebae207080.l0`.

ArcGIS FeatureServer layer 'Reporting Areas' from 'VaccineDistribution_public'. A feature layer used to store vaccine distribution metrics for a given set of reporting areas.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b8ebae207080467bba540296b1279c35
- Service: https://services8.arcgis.com/0PUGqRSJ5qYd4bLX/arcgis/rest/services/VaccineDistribution_public/FeatureServer
- Layer: `Reporting Areas` (`esriGeometryPolygon`)
- Owner: `Makati.UDDGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
