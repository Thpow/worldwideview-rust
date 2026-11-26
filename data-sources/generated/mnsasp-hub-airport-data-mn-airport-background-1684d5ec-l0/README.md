# MnSASP Hub Airport Data — MN Airport Background

WorldWideView Rust data-source package for `arcgis.1684d5ec3646.l0`.

ArcGIS FeatureServer layer 'MN Airport Background' from 'MnSASP Hub Airport Data'. This Feature Layer represents the base airport dataset collected throughout the 2022 MnSASP to store all the airport-specific data points that have an FAA ID associated with each record to link tabular and spatial data points together. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1684d5ec3646405da6990389589da273
- Service: https://services.arcgis.com/qWbGMYB49y8mLbRt/arcgis/rest/services/MnSASP_Hub_Airport_Data_(Public_View)/FeatureServer
- Layer: `MN Airport Background` (`esriGeometryPoint`)
- Owner: `damir.hrnjez_mndot`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
