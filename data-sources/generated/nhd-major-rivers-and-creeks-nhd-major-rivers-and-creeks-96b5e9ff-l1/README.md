# NHD Major Rivers and Creeks

WorldWideView Rust data-source package for `arcgis.96b5e9ff480d.l1`.

ArcGIS FeatureServer layer 'NHD_Major_Rivers_and_Creeks' from 'NHD_Major_Rivers_and_Creeks'. This is a derivative data set showing major rivers and creeks in California. The original data set was not produced by DWR. Data were originally developed and...

- ArcGIS item: https://www.arcgis.com/home/item.html?id=96b5e9ff480d43efa3ebf63519e00ada
- Service: https://services.arcgis.com/aa38u6OgfNoCkTJ6/arcgis/rest/services/NHD_Major_Rivers_and_Creeks/FeatureServer
- Layer: `NHD_Major_Rivers_and_Creeks` (`esriGeometryPolyline`)
- Owner: `Amanda.Ott@water.ca.gov_DWR`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
