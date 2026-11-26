# ITD Airport Facilities — Idaho Airports

WorldWideView Rust data-source package for `arcgis.889030edb320.l0`.

ArcGIS FeatureServer layer 'Idaho Airports' from 'ITD Airport Facilities'. The Idaho Transporation Department (ITD) Airport Facilities feature layer includes all airports that are found within the Idaho Airport Facilities Directory that is published annually by the ITD Division of Aeronautics.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=889030edb3204adf86ba9901cff51262
- Service: https://services1.arcgis.com/Qqv4dYPC8Vv8e3c3/arcgis/rest/services/ITD_Airport_Facilities/FeatureServer
- Layer: `Idaho Airports` (`esriGeometryPoint`)
- Owner: `ITDGISdata`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
