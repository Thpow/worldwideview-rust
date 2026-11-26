# Maine Healthy Beaches — MHB BMA

WorldWideView Rust data-source package for `arcgis.d0b9ed976369.l2`.

ArcGIS FeatureServer layer 'MHB_BMA' from 'Maine Healthy Beaches'. Layers showing MHB Beach Management Areas and Sites

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d0b9ed9763694f3397e3182364c40ba0
- Service: https://services1.arcgis.com/RbMX0mRVOFNTdLzd/arcgis/rest/services/Maine_Healthy_Beaches/FeatureServer
- Layer: `MHB_BMA` (`esriGeometryPoint`)
- Owner: `Becky.Schaffner@maine.gov_maine`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
