# North America Commercial Marine Vessel SO₂ Air Emissions 2002 — marineemissions

WorldWideView Rust data-source package for `arcgis.e274de3cce2a.l0`.

ArcGIS FeatureServer layer 'marineemissions' from 'North America Commercial Marine Vessel SO₂ Air Emissions 2002'. This layer produced by the Commission for Environmental Cooperation (CEC) illustrates the estimated air emissions of sulfur (SOx as SO₂) from cargo traffic in shipping lanes serving North American coastlines in 2002. SO₂ emissions were estimated using the Waterway Network Ship Traffic, Energy and Environment Model (STEEM).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e274de3cce2a4342a536a188165e0d50
- Service: https://services7.arcgis.com/oF9CDB4lUYF7Um9q/arcgis/rest/services/NA_Commercial_Marine_Vessel_SO2_Air_Emissions_2002/FeatureServer
- Layer: `marineemissions` (`esriGeometryPolygon`)
- Owner: `CECAtlas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
