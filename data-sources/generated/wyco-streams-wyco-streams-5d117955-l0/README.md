# Wyco Streams

WorldWideView Rust data-source package for `arcgis.5d117955979a.l0`.

ArcGIS FeatureServer layer 'Wyco_Streams' from 'Wyco_Streams'. This dataset provides a summary of general water quality conditions, tracks the degree to which a waterbody supports its designated uses, and monitors progress toward the identification and resolution of water quality problems, pollutants, and sources.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5d117955979a4fb4adc2111782af816f
- Service: https://services3.arcgis.com/Sq7KUOgahdDkqoAp/arcgis/rest/services/Wyco_Streams/FeatureServer
- Layer: `Wyco_Streams` (`esriGeometryPolyline`)
- Owner: `jcraigmile_wyco`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
