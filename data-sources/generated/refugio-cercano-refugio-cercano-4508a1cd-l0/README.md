# Refugio Cercano

WorldWideView Rust data-source package for `arcgis.4508a1cd44d9.l0`.

ArcGIS FeatureServer layer 'Refugio_Cercano' from 'Refugio Cercano'. Estos puntos representan el lugar al que las personas deben evacuar en caso de un Tsunami con origen cercano.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4508a1cd44d94bb3888a2dd431139031
- Service: https://services3.arcgis.com/vF5meFYES9JqHHlg/arcgis/rest/services/Refugio_Cercano/FeatureServer
- Layer: `Refugio_Cercano` (`esriGeometryPoint`)
- Owner: `SINAMOT-UNA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
