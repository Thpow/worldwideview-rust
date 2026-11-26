# Balancing Authority Energy Summary — Balancing Authorities Summary

WorldWideView Rust data-source package for `arcgis.b7821f7c9ce1.l31`.

ArcGIS FeatureServer layer 'Balancing_Authorities_Summary' from 'Balancing Authority Energy Summary'. Summaries of electricity demand and generation by fuel type across balancing authorities in the United States, based on daily and hourly outputs from U.S. Energy Information Administration (EIA).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b7821f7c9ce14fabb47e3fcae6a35c77
- Service: https://services8.arcgis.com/peDZJliSvYims39Q/arcgis/rest/services/Balancing_Authorities_Summary/FeatureServer
- Layer: `Balancing_Authorities_Summary` (`esriGeometryPolygon`)
- Owner: `esri_policymaps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
