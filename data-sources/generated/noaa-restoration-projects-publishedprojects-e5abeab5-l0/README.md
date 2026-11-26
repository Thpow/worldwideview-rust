# NOAA Restoration Projects — Published Projects

WorldWideView Rust data-source package for `arcgis.e5abeab58a37.l0`.

ArcGIS FeatureServer layer 'PublishedProjects' from 'NOAA Restoration Projects'. This dataset displays nationwide point locations for NOAA's restoration project records.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e5abeab58a37455d9aea8e2ac8dab886
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/PublishedProjects/FeatureServer
- Layer: `PublishedProjects` (`esriGeometryPoint`)
- Owner: `renee.eaton_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
