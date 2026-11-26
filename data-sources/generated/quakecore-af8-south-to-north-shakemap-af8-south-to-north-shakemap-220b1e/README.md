# QuakeCoRE AF8 South to North Shakemap

WorldWideView Rust data-source package for `arcgis.220b1ee018a6.l0`.

ArcGIS FeatureServer layer 'AF8_South_to_North_Shakemap' from 'QuakeCoRE AF8 South to North Shakemap'. This feature layer represents the modelled maximum credible shaking for a South to North magnitude 8 (Mw 8.0) earthquake on the Alpine Fault of New Zealand. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=220b1ee018a64e1b8256ff53748a801b
- Service: https://services7.arcgis.com/NNoivt2IKUC8czGf/arcgis/rest/services/AF8_South_to_North_Shakemap/FeatureServer
- Layer: `AF8_South_to_North_Shakemap` (`esriGeometryPolygon`)
- Owner: `canterburycdem`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
