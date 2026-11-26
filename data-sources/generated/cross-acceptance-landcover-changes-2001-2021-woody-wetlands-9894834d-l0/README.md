# Woody Wetlands

WorldWideView Rust data-source package for `arcgis.9894834dcfdb.l0`.

ArcGIS FeatureServer layer 'Woody Wetlands' from 'Cross Acceptance Landcover Changes 2001-2021 '. Gains and losses by each landcover type from 2001 to 2021. Will be used for cross acceptance

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9894834dcfdb4729880b9e30d634e92b
- Service: https://services1.arcgis.com/PsDtSYIjNsyfjwcX/arcgis/rest/services/Cross_Acceptance_Landcover_Changes_2001_2021_WFL1/FeatureServer
- Layer: `Woody Wetlands` (`esriGeometryPolygon`)
- Owner: `MonmouthNJGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
