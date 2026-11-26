# Intracoastal Waterway

WorldWideView Rust data-source package for `arcgis.330eafa313a3.l0`.

ArcGIS FeatureServer layer 'Intracoastal_Waterway' from 'Intracoastal_Waterway'. The approximate alignment of the Gulf Intracoastal Waterway as it passes through Mississippi Sound, Mobile Bay, Bon Secour Bay and Perdido Bay.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=330eafa313a347e8bd4fbcfd3c5f09a7
- Service: https://services7.arcgis.com/jcVUvxpWnajErgCr/arcgis/rest/services/Intracoastal_Waterway/FeatureServer
- Layer: `Intracoastal_Waterway` (`esriGeometryPolyline`)
- Owner: `rrigby_ALDCNR`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
