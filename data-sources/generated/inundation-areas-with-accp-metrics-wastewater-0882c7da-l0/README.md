# Inundation Areas with ACCP Metrics — Wastewater

WorldWideView Rust data-source package for `arcgis.0882c7da874a.l0`.

ArcGIS FeatureServer layer 'Wastewater' from 'Inundation Areas with ACCP Metrics'. The inundation area s are the results of computer model simulations of the "50-year","100-year", and “500-year” storms. Various ACCP attributes add to roll up values of transportation, cultural, and wastewater values.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0882c7da874a45969d777a3516bb34f1
- Service: https://services2.arcgis.com/sdTb0lsRURdKFejG/arcgis/rest/services/Inundation_Areas_with_ACCP_Metrics/FeatureServer
- Layer: `Wastewater` (`esriGeometryPoint`)
- Owner: `rdopsovic_cesamusace`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
