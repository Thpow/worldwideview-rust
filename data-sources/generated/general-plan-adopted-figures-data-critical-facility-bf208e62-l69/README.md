# General Plan Adopted Figures Data — Critical Facility

WorldWideView Rust data-source package for `arcgis.bf208e62bc23.l69`.

ArcGIS FeatureServer layer 'Critical Facility' from 'General Plan Adopted Figures Data'. GIS data layers from the adopted General Plan dated February 27, 2019, including amendents adopted on December 11, 2019 and further updates through June 2021.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bf208e62bc23416980b6836523867778
- Service: https://services1.arcgis.com/r6QlyAADl0kfhp1m/arcgis/rest/services/General_Plan_Adopted_Figures_Data/FeatureServer
- Layer: `Critical Facility` (`esriGeometryPoint`)
- Owner: `egagoladmin_elkmap`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
