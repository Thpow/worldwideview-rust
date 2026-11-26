# Peaceful Protests — nigeriachange

WorldWideView Rust data-source package for `arcgis.507a70114449.l0`.

ArcGIS FeatureServer layer 'nigeriachange' from 'PeacefulProtests'. Percentage of ACLED events that were peaceful protests per state from 2017 - 2021, along with an additional map of the % change between 2017 and 2021.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=507a701144494898833e878585b00253
- Service: https://services7.arcgis.com/asooFgbHUBB8r9Qi/arcgis/rest/services/PeacefulProtests/FeatureServer
- Layer: `nigeriachange` (`esriGeometryPolygon`)
- Owner: `R1066617@nzdf.mil.nz_nzdf`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
