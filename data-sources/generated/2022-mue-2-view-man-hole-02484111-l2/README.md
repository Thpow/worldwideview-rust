# 2022 MUE 2 view — Man Hole

WorldWideView Rust data-source package for `arcgis.02484111f760.l2`.

ArcGIS FeatureServer layer 'Man Hole' from '2022_MUE_2_view'. Map for viewing all 2022 sewer locates by MUE

- ArcGIS item: https://www.arcgis.com/home/item.html?id=02484111f7604731a2ad13bd8e252eb0
- Service: https://services.arcgis.com/T2graiaSQnlmwwmp/arcgis/rest/services/2022_MUE_2_view/FeatureServer
- Layer: `Man Hole` (`esriGeometryPoint`)
- Owner: `Chase.Hanson@cmsenergy.com_CMS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
