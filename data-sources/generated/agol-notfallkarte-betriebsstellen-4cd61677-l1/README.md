# AGOL Notfallkarte — Betriebsstellen

WorldWideView Rust data-source package for `arcgis.4cd616770b46.l1`.

ArcGIS FeatureServer layer 'Betriebsstellen' from 'AGOL_NOTFALLKARTE'. Daten für Notfallkarte mit Informationen für Einsatzkräfte: Betriebsstellen, HM, LSW-Türen, Eisenbahnkreuzungen, Tunnel, Strecke, Lärmschutzwände

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4cd616770b46401cb47a368f9d81c06b
- Service: https://services5.arcgis.com/jHdCsOKkBSDKvuhr/arcgis/rest/services/AGOL_NOTFALLKARTE/FeatureServer
- Layer: `Betriebsstellen` (`esriGeometryPoint`)
- Owner: `RailMaps_redakteur`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
