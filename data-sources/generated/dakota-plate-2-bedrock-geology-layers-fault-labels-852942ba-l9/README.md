# Dakota Plate 2 — Fault labels

WorldWideView Rust data-source package for `arcgis.852942bae6e4.l9`.

ArcGIS FeatureServer layer 'Fault labels' from 'Dakota Plate 2: Bedrock Geology Layers'. The bedrock geology map shows how the bedrock surface would appear in Dakota County, Minnesota if it were viewed from an aerial perspective and the overlying Quaternary sediments were stripped away.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=852942bae6e444518e7df6cb90999ef3
- Service: https://services.arcgis.com/8df8p0NlLFEShl0r/arcgis/rest/services/Dakota_Plate_2__Bedrock_Geology_WFL1/FeatureServer
- Layer: `Fault labels` (`esriGeometryPoint`)
- Owner: `franc944_UMN`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
