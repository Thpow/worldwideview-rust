# Coastal Flood Layers ARI100

WorldWideView Rust data-source package for `arcgis.9fef3132380e.l17`.

ArcGIS FeatureServer layer 'CoastalFloodLayersARI100' from 'CoastalFloodLayersARI100'. New Zealand 1% AEP Extreme Sea Level Flooding Map provides a modelled representation of New Zealand’s 1% annual exceedance probability (AEP), or 1-in-100 chance of occurring in any one year, extreme sea level (ESL) flooding under current sea level conditions and relative sea level rise (RSLR).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9fef3132380e473eb5daa28b5293ba62
- Service: https://services3.arcgis.com/fp1tibNcN9mbExhG/arcgis/rest/services/CoastalFloodLayersARI100/FeatureServer
- Layer: `CoastalFloodLayersARI100` (`esriGeometryPolygon`)
- Owner: `sturmanjd_NIWA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
