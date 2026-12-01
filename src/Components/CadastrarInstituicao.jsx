import React, { useCallback, useEffect, useMemo, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  formatCnpjInput,
  formatPhoneInput,
} from "../utils/inputFormatters";
import SidebarNavigation from "./SidebarNavigation";
import UserProfileButton from "./UserProfileButton";
import "../Styles/Dashboard.css";
import "../Styles/Instituicoes.css";

const emptyForm = {
  name: "",
  cnpj: "",
  institution_type: "Publica",
  telephone: "",
  location: "",
};

function CadastrarInstituicao({ onInstituicaoCadastrada, onNavigate }) {
  const [institutions, setInstitutions] = useState([]);
  const [formData, setFormData] = useState(emptyForm);
  const [editingId, setEditingId] = useState(null);
  const [search, setSearch] = useState("");
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState("");
  const [success, setSuccess] = useState("");

  const loadInstitutions = useCallback(async () => {
    setLoading(true);
    setError("");
    try {
      setInstitutions(await invoke("list_institutions"));
    } catch (err) {
      console.error("Erro ao carregar instituições:", err);
      setError(`Não foi possível carregar as instituições: ${err}`);
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    loadInstitutions();
  }, [loadInstitutions]);

  const filteredInstitutions = useMemo(() => {
    const query = search.trim().toLocaleLowerCase("pt-BR");
    return institutions.filter((institution) =>
      [
        institution.name,
        institution.cnpj,
        formatCnpjInput(institution.cnpj),
        institution.telephone,
        institution.location,
      ]
        .filter(Boolean)
        .join(" ")
        .toLocaleLowerCase("pt-BR")
        .includes(query),
    );
  }, [institutions, search]);

  const resetForm = () => {
    setFormData(emptyForm);
    setEditingId(null);
  };

  const handleChange = (event) => {
    const { name, value } = event.target;
    setFormData((current) => ({
      ...current,
      [name]:
        name === "cnpj"
          ? formatCnpjInput(value)
          : name === "telephone"
            ? formatPhoneInput(value)
            : value,
    }));
  };

  const handleSubmit = async (event) => {
    event.preventDefault();
    setError("");
    setSuccess("");
    setSaving(true);

    const institution = {
      id: editingId,
      name: formData.name.trim(),
      cnpj: formData.cnpj,
      institution_type: formData.institution_type,
      telephone: formData.telephone.trim() ? formData.telephone : null,
      location: formData.location.trim() ? formData.location.trim() : null,
    };

    try {
      const savedInstitution = await invoke(
        editingId === null ? "create_institution" : "update_institution",
        { institution },
      );
      setSuccess(
        editingId === null
          ? `Instituição "${savedInstitution.name}" cadastrada com sucesso.`
          : `Instituição "${savedInstitution.name}" atualizada com sucesso.`,
      );
      resetForm();
      await loadInstitutions();
      if (editingId === null) onInstituicaoCadastrada?.(savedInstitution);
    } catch (err) {
      console.error("Erro ao salvar instituição:", err);
      setError(String(err));
    } finally {
      setSaving(false);
    }
  };

  const handleEdit = (institution) => {
    setError("");
    setSuccess("");
    setEditingId(institution.id);
    setFormData({
      name: institution.name,
      cnpj: formatCnpjInput(institution.cnpj),
      institution_type: institution.institution_type,
      telephone: institution.telephone ?? "",
      location: institution.location ?? "",
    });
  };

  const renderInstitutionTable = (type, title) => {
    const rows = filteredInstitutions.filter(
      (institution) => institution.institution_type === type,
    );

    return (
      <section className="institutions-type-section" key={type}>
        <h3 className="institutions-type-title">{title} ({rows.length})</h3>
        <div className="institutions-table-scroll">
          <table className="institutions-table">
            <thead>
              <tr>
                <th>Instituição</th>
                <th>CNPJ</th>
                <th>Telefone</th>
                <th>Endereço / Localização</th>
                <th>Ações</th>
              </tr>
            </thead>
            <tbody>
              {loading ? (
                <tr><td colSpan="5" className="institutions-table-empty">Carregando instituições...</td></tr>
              ) : rows.length === 0 ? (
                <tr><td colSpan="5" className="institutions-table-empty">Nenhuma instituição encontrada.</td></tr>
              ) : rows.map((institution) => (
                <tr key={institution.id}>
                  <td className="institution-name-cell">{institution.name}</td>
                  <td>{formatCnpjInput(institution.cnpj)}</td>
                  <td>{institution.telephone || "—"}</td>
                  <td>{institution.location || "—"}</td>
                  <td>
                    <button
                      type="button"
                      className="institution-button small secondary"
                      onClick={() => handleEdit(institution)}
                    >
                      Editar
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </section>
    );
  };

  return (
    <div className="dashboard-container institutions-screen">
      <SidebarNavigation onNavigate={onNavigate} activeScreen="instituicoes" />

      <div className="main-wrapper">
        <main className="dashboard-content">
          <header className="dashboard-header institutions-page-header">
            <div>
              <h1>Instituições</h1>
              <p>Cadastre e mantenha as instituições vinculadas aos contratos.</p>
            </div>
            <UserProfileButton onClick={() => onNavigate?.("perfil")} />
          </header>

          {error && <div role="alert" className="institutions-notice error">{error}</div>}
          {success && <div role="status" className="institutions-notice success">{success}</div>}

          <section className="institutions-panel">
            <h2 className="institutions-section-title">
              {editingId === null ? "Cadastrar instituição" : "Editar instituição"}
            </h2>
            <form onSubmit={handleSubmit} className="institutions-form">
              <label>
                Nome da instituição
                <input required value={formData.name} name="name" onChange={handleChange} />
              </label>
              <label>
                CNPJ
                <input required maxLength={18} placeholder="11.222.333/0001-81" value={formData.cnpj} name="cnpj" onChange={handleChange} />
              </label>
              <label>
                Tipo
                <select value={formData.institution_type} name="institution_type" onChange={handleChange}>
                  <option value="Publica">Pública</option>
                  <option value="Privada">Privada</option>
                </select>
              </label>
              <label>
                Telefone
                <input type="tel" maxLength={15} placeholder="(49) 99999-9999" value={formData.telephone} name="telephone" onChange={handleChange} />
              </label>
              <label className="institution-location-field">
                Endereço / Localização
                <input value={formData.location} name="location" onChange={handleChange} />
              </label>
              <div className="institutions-form-actions">
                {editingId !== null && (
                  <button type="button" className="institution-button secondary" onClick={resetForm}>
                    Cancelar
                  </button>
                )}
                <button type="submit" className="institution-button primary" disabled={saving}>
                  {saving ? "Salvando..." : editingId === null ? "Cadastrar instituição" : "Salvar alterações"}
                </button>
              </div>
            </form>
          </section>

          <section className="institutions-panel">
            <div className="institutions-catalog-header">
              <h2 className="institutions-section-title">
                Instituições cadastradas ({filteredInstitutions.length})
              </h2>
              <input
                type="search"
                value={search}
                onChange={(event) => setSearch(event.target.value)}
                placeholder="Buscar por nome, CNPJ ou telefone"
                aria-label="Buscar instituições"
              />
            </div>
            <div className="institutions-groups">
              {renderInstitutionTable("Publica", "Instituições públicas")}
              {renderInstitutionTable("Privada", "Instituições privadas")}
            </div>
          </section>
        </main>
      </div>
    </div>
  );
}

export default CadastrarInstituicao;
