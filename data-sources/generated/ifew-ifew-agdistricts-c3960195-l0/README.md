# IFEW — IFEW Agdistricts

WorldWideView Rust data-source package for `arcgis.c3960195a27c.l0`.

ArcGIS FeatureServer layer 'IFEW_Agdistricts' from 'IFEW'. This is a dataset developed for the IFEWs. The Ag data (animal and crop) are obtained from USDA quickstats. Nitrogen rates are obtained from the N fertilizer of Peiyu Cao research team. Considering the mentioned data our inputs, using Vishal's equations from 'System Modeling and Sensitivity Analysis of the Iowa Food-Water-Energy Nexus' we obtained 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c3960195a27c41019185f02eee6ff6eb
- Service: https://services.arcgis.com/XORNS2fPFySPlBgy/arcgis/rest/services/IFEW/FeatureServer
- Layer: `IFEW_Agdistricts` (`esriGeometryPolygon`)
- Owner: `jbrittes@iastate.edu_ISUGISF`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
