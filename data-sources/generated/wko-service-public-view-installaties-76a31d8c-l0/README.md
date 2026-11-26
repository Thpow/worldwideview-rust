# WKO service public view — Installaties

WorldWideView Rust data-source package for `arcgis.76a31d8c77fb.l0`.

ArcGIS FeatureServer layer 'Installaties' from 'WKO_service_public_view'. Deze feature Layer is een samenstelling van Open bodemenergiesystemen, Gesloten bodemenergiesystemen, Grondwateronttrekking en bijbehorende Installaties ten behoeve van de WKO-bodemenergietool. Gegevens zijn gekoppeld o.b.v. het installatie_id. Deze view wordt gebruikt in de WebMap van de WKO tool die te benaderen is via https://wkotool.nl

- ArcGIS item: https://www.arcgis.com/home/item.html?id=76a31d8c77fb4c77968387231d23e80a
- Service: https://services.arcgis.com/kE0BiyvJHb5SwQv7/arcgis/rest/services/WKO_service_public_view/FeatureServer
- Layer: `Installaties` (`esriGeometryPoint`)
- Owner: `GISCompetenceCenter_EZ`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
