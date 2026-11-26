# Battles

WorldWideView Rust data-source package for `arcgis.91d3e536805e.l1`.

ArcGIS FeatureServer layer 'Battles' from 'Armed Conflict Location & Event Data (ACLED) April 2018 - February 2021'. This point feature class provides a worldwide layer of conflicts and violence between April 2018 and February 2021.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=91d3e536805e4803bcd6086749fb1132
- Service: https://services2.arcgis.com/FtJyXM7nBotS8g5t/arcgis/rest/services/ACLED_Events_Apr2018_through_Feb2021/FeatureServer
- Layer: `Battles` (`esriGeometryPoint`)
- Owner: `hhochmair_FIUGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
