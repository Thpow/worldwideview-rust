# B.C. Drought Information Portal - Historical Drought Monitoring Summary Reports — drought

WorldWideView Rust data-source package for `arcgis.bf10f290217a.l0`.

ArcGIS FeatureServer layer 'drought_report_archive' from 'B.C. Drought Information Portal - Historical Drought Monitoring Summary Reports'. This feature contains the drought monitoring summary reports for 2025. New reports are submitted as the drought season progresses, and can be accessed through the Drought Monitoring Summaries Archive page in the B.C. Drought Information Portal: Historical Drought Levels App. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bf10f290217a4f17a014aa01e25fc887
- Service: https://services1.arcgis.com/xeMpV7tU1t4KD3Ei/arcgis/rest/services/service_67ff143482254457af94c000401a2a76_form/FeatureServer
- Layer: `drought_report_archive` (`esriGeometryPoint`)
- Owner: `Eli.Braunstein.GeoHUB`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
