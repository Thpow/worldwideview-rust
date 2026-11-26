# Broward County Environmental Monitoring 2021 — Sea Turtle Nests

WorldWideView Rust data-source package for `arcgis.efe6395d20a5.l1`.

ArcGIS FeatureServer layer 'Sea Turtle Nests' from 'Broward County Environmental Monitoring 2021'. Environmental monitoring layers for Broward County, Florida, including sea turtle nests, coral monitoring sites, vessel mooring buoys, and air quality records.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=efe6395d20a541f2bdd34c5d7cb77193
- Service: https://services.arcgis.com/JMAJrTsHNLrSsWf5/arcgis/rest/services/Sea_Turtle_Nesting_2021/FeatureServer
- Layer: `Sea Turtle Nests` (`esriGeometryPoint`)
- Owner: `arobins_BCGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
