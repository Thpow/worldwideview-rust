# Disaster Risk Data — ADM Full

WorldWideView Rust data-source package for `arcgis.921293672f4e.l0`.

ArcGIS FeatureServer layer 'ADM_Full' from 'Disaster Risk Data'. To see how this was generated, head to the Github account www.github.com/hamishwp/RiXie and look in Main.R

- ArcGIS item: https://www.arcgis.com/home/item.html?id=921293672f4e4dbeb489b66df1fc0ea4
- Service: https://services5.arcgis.com/NH6r1LZCjFv2ufdI/arcgis/rest/services/All_countries_RiXie_dashboard_shapefile/FeatureServer
- Layer: `ADM_Full` (`esriGeometryPolygon`)
- Owner: `UN-DRR`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
