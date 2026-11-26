# ProRail Afscherming — Toegangspoort (in hek)

WorldWideView Rust data-source package for `arcgis.624b7f594d15.l0`.

ArcGIS FeatureServer layer 'Toegangspoort (in hek)' from 'ProRail Afscherming'. Deze feature service bevat kaartlagen met betrekking tot de afscherming van de spoorbaan en bevat de kaartlagen: toegangspoort (in hek), tunnel-vluchtdeur, geluidsscherm, haag, hekwerk en arbo-veiligheidshekwerk.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=624b7f594d15426ebdf5f90e4ccaeb76
- Service: https://maps.prorail.nl/arcgis/rest/services/Afscherming/FeatureServer
- Layer: `Toegangspoort (in hek)` (`esriGeometryPoint`)
- Owner: `ProRail_content`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
