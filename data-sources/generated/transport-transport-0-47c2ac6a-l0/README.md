# transport — transport 0

WorldWideView Rust data-source package for `arcgis.47c2ac6a55ba.l0`.

ArcGIS FeatureServer layer 'transport_0' from 'transport'. Linéaires représentant le réseau d'eau industrielle, les lignes de bus de la CUD, les routes principales situés sur les territoires de la CUD et de la CCHF, les réseaux de chaleur de Dunkerque et Grande Synthe, ainsi que le tunnel sous la Manche et le projet Canal Seine Nord.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=47c2ac6a55ba4238bd88b71d7fca5384
- Service: https://services-eu1.arcgis.com/LECtQF4gFoj63H2c/arcgis/rest/services/transport/FeatureServer
- Layer: `transport_0` (`esriGeometryPolyline`)
- Owner: `Dunkerque_Promotion`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
