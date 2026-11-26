# Pathway_WFL1: SMART Station

WorldWideView Rust data-source package for `arcgis.8a82972a2723.l22`.

ArcGIS FeatureServer layer 'SMART Station' from 'Pathway_WFL1'. SMART Pathway/Great Redwood Trail Southern Segment online map showing completed sections, future sections, and approximately parallel paths that help fill in the current gaps

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8a82972a272345348671917f1552940d
- Service: https://services2.arcgis.com/WJKy6VWTZCGJ0Mi9/arcgis/rest/services/Pathway_WFL1/FeatureServer
- Layer: `SMART Station` (`esriGeometryPoint`)
- Owner: `zunruh_smarttrain`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
