# Dude District Map Service — Car Counters

WorldWideView Rust data-source package for `arcgis.a1b1aa04d7f1.l3`.

ArcGIS FeatureServer layer 'Car Counters' from 'DudeDistrictMapService'. Service used with Asset Essentials for displaying assets

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a1b1aa04d7f140988a3fe0faa7d57b88
- Service: https://services5.arcgis.com/fui97fnwp2uOvw2J/arcgis/rest/services/DudeDistrictMap/FeatureServer
- Layer: `Car Counters` (`esriGeometryPoint`)
- Owner: `dweeden`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
